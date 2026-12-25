use crate::backend::{Pose, PuppetBackend};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use upap_proto::{
    ActionPlay, ActionStop, Capabilities, ChannelSet, Envelope, EventPayload, Hello, Interrupt,
    InterruptScope, ProtocolError, Source, SpeechSet, StateSnapshot, TrackKey, TrackSubmit,
    Welcome, PROTOCOL, VERSION,
};
use uuid::Uuid;

#[derive(Debug, Clone)]
struct LayerWrite {
    value: f32,
}

#[derive(Debug, Clone)]
struct ActiveAction {
    id: String,
    source: Source,
    started_ms: u64,
    duration_ms: u64,
    kind_oneshot: bool,
}

#[derive(Debug, Clone)]
struct ActiveTrack {
    id: String,
    source: Source,
    started_ms: u64,
    keys: Vec<TrackKey>,
    duration_ms: u64,
}

#[derive(Debug)]
pub struct HandleResult {
    pub replies: Vec<Envelope>,
}

pub struct Runtime {
    backend: Box<dyn PuppetBackend>,
    capabilities: Capabilities,
    now_ms: u64,
    session_id: Option<String>,
    controller_source: Source,
    layers: HashMap<Source, BTreeMap<String, LayerWrite>>,
    action: Option<ActiveAction>,
    tracks: Vec<ActiveTrack>,
    speech: String,
    blink_phase_ms: u64,
    event_seq: u64,
}

impl Runtime {
    pub fn new(backend: Box<dyn PuppetBackend>) -> Self {
        let capabilities = backend.capabilities();
        let mut runtime = Self {
            backend,
            capabilities,
            now_ms: 0,
            session_id: None,
            controller_source: Source::Ai,
            layers: HashMap::new(),
            action: None,
            tracks: Vec::new(),
            speech: "idle".into(),
            blink_phase_ms: 0,
            event_seq: 0,
        };
        runtime.reset_defaults();
        runtime.apply();
        runtime
    }

    pub fn now_ms(&self) -> u64 {
        self.now_ms
    }

    pub fn capabilities(&self) -> &Capabilities {
        &self.capabilities
    }

    pub fn native_snapshot(&self) -> BTreeMap<String, f32> {
        self.backend.native_snapshot()
    }

    pub fn snapshot(&self) -> StateSnapshot {
        let (channels, owners) = self.resolved_channels();
        StateSnapshot {
            speech: self.speech.clone(),
            action: self.action.as_ref().map(|item| item.id.clone()),
            tracks: self.tracks.iter().map(|item| item.id.clone()).collect(),
            channels,
            owners: owners
                .into_iter()
                .map(|(k, v)| (k, v.as_str().to_string()))
                .collect(),
        }
    }

    pub fn tick(&mut self, dt_ms: u64) -> Vec<Envelope> {
        self.now_ms = self.now_ms.saturating_add(dt_ms);
        self.blink_phase_ms = self.blink_phase_ms.saturating_add(dt_ms);
        let mut events = Vec::new();
        self.apply_idle();
        events.extend(self.advance_action());
        events.extend(self.advance_tracks());
        self.apply();
        events
    }

    pub fn handle(&mut self, envelope: Envelope) -> HandleResult {
        match self.dispatch(&envelope) {
            Ok(replies) => HandleResult { replies },
            Err(err) => HandleResult {
                replies: vec![Envelope::new(
                    envelope.id,
                    "error",
                    serde_json::to_value(err.payload()).unwrap_or(Value::Null),
                )],
            },
        }
    }

    fn dispatch(&mut self, envelope: &Envelope) -> Result<Vec<Envelope>, ProtocolError> {
        if envelope.v != 1 {
            return Err(ProtocolError::InvalidMessage {
                message: format!("unsupported envelope version {}", envelope.v),
            });
        }
        match envelope.ty.as_str() {
            "hello" => self.on_hello(envelope),
            "bye" => {
                self.session_id = None;
                self.interrupt(InterruptScope::All);
                Ok(vec![Envelope::new(envelope.id.clone(), "ok", json!({}))])
            }
            "capabilities.get" => {
                self.require_session()?;
                Ok(vec![Envelope::new(
                    envelope.id.clone(),
                    "capabilities",
                    serde_json::to_value(&self.capabilities).unwrap(),
                )])
            }
            "action.play" => self.on_action_play(envelope),
            "action.stop" => self.on_action_stop(envelope),
            "interrupt" => self.on_interrupt(envelope),
            "track.submit" => self.on_track_submit(envelope),
            "track.cancel" => self.on_track_cancel(envelope),
            "channel.set" => self.on_channel_set(envelope, false),
            "channel.stream" => self.on_channel_set(envelope, true),
            "speech.set" => self.on_speech_set(envelope),
            "state.get" => {
                self.require_session()?;
                Ok(vec![Envelope::new(
                    envelope.id.clone(),
                    "state.snapshot",
                    serde_json::to_value(self.snapshot()).unwrap(),
                )])
            }
            other => Err(ProtocolError::UnknownType {
                ty: other.to_string(),
            }),
        }
    }

    fn on_hello(&mut self, envelope: &Envelope) -> Result<Vec<Envelope>, ProtocolError> {
        let hello: Hello = envelope.parse_payload()?;
        if hello.protocol != PROTOCOL {
            return Err(ProtocolError::Rejected {
                message: format!("unsupported protocol {}", hello.protocol),
            });
        }
        self.controller_source = hello.source;
        let session_id = Uuid::new_v4().to_string();
        self.session_id = Some(session_id.clone());
        let welcome = Welcome {
            session_id,
            puppet_id: self.capabilities.puppet.id.clone(),
            protocol: PROTOCOL.into(),
            version: VERSION.into(),
            capabilities: self.capabilities.clone(),
        };
        Ok(vec![
            Envelope::new(
                envelope.id.clone(),
                "welcome",
                serde_json::to_value(welcome).unwrap(),
            ),
            self.event(
                "puppet.ready",
                json!({ "puppetId": self.capabilities.puppet.id }),
            ),
        ])
    }

    fn on_action_play(&mut self, envelope: &Envelope) -> Result<Vec<Envelope>, ProtocolError> {
        self.require_session()?;
        let req: ActionPlay = envelope.parse_payload()?;
        let decl = self
            .capabilities
            .action(&req.action)
            .cloned()
            .ok_or_else(|| ProtocolError::InvalidAction {
                id: req.action.clone(),
            })?;
        if self.action.is_some() && !req.interrupt {
            return Err(ProtocolError::Conflict {
                message: "another action is active".into(),
            });
        }
        let mut replies = Vec::new();
        if self.action.is_some() {
            replies.extend(self.stop_action(true));
        }
        let source = req.priority.unwrap_or(self.controller_source);
        self.backend.play_native_action(&decl.id);
        if decl.id.starts_with("expression.") {
            self.write_expression(&decl.id, source);
        } else if decl.id != "idle" {
            self.write_action_pose(&decl.id, source, 0);
        }
        self.action = Some(ActiveAction {
            id: decl.id.clone(),
            source,
            started_ms: self.now_ms,
            duration_ms: decl.duration_ms,
            kind_oneshot: matches!(decl.kind, upap_proto::ActionKind::Oneshot),
        });
        self.apply();
        replies.push(Envelope::new(
            envelope.id.clone(),
            "ok",
            json!({ "action": decl.id }),
        ));
        replies.push(self.event("action.started", json!({ "action": decl.id })));
        Ok(replies)
    }

    fn on_action_stop(&mut self, envelope: &Envelope) -> Result<Vec<Envelope>, ProtocolError> {
        self.require_session()?;
        let req: ActionStop = envelope.parse_payload().unwrap_or_default();
        if let (Some(current), Some(wanted)) = (&self.action, req.action.as_ref()) {
            if &current.id != wanted {
                return Err(ProtocolError::InvalidAction { id: wanted.clone() });
            }
        }
        let mut replies = self.stop_action(false);
        replies.insert(0, Envelope::new(envelope.id.clone(), "ok", json!({})));
        self.apply();
        Ok(replies)
    }

    fn on_interrupt(&mut self, envelope: &Envelope) -> Result<Vec<Envelope>, ProtocolError> {
        self.require_session()?;
        let req: Interrupt = envelope.parse_payload().unwrap_or_default();
        let replies = self.interrupt(req.scope);
        let mut out = vec![Envelope::new(envelope.id.clone(), "ok", json!({}))];
        out.extend(replies);
        self.apply();
        Ok(out)
    }

    fn on_track_submit(&mut self, envelope: &Envelope) -> Result<Vec<Envelope>, ProtocolError> {
        self.require_session()?;
        let req: TrackSubmit = envelope.parse_payload()?;
        if req.keys.is_empty() {
            return Err(ProtocolError::InvalidMessage {
                message: "track keys must not be empty".into(),
            });
        }
        let mut keys = Vec::new();
        let mut events = Vec::new();
        for mut key in req.keys {
            let (resolved, degrade) = self.capabilities.resolve_channel(&key.channel)?;
            if let Some(rule) = degrade {
                events.push(self.event(
                    "degraded",
                    json!({ "from": rule.from, "to": rule.to, "trackId": req.track_id }),
                ));
            }
            key.channel = resolved;
            if let Some(decl) = self.capabilities.channel(&key.channel) {
                key.value = decl.clamp(key.value);
            }
            keys.push(key);
        }
        let duration_ms = keys.iter().map(|key| key.t_ms).max().unwrap_or(0);
        let source = req.priority.unwrap_or(self.controller_source);
        self.tracks.retain(|track| track.id != req.track_id);
        self.tracks.push(ActiveTrack {
            id: req.track_id.clone(),
            source,
            started_ms: self.now_ms,
            keys,
            duration_ms,
        });
        self.sample_tracks();
        self.apply();
        let mut replies = vec![Envelope::new(
            envelope.id.clone(),
            "ok",
            json!({ "trackId": req.track_id }),
        )];
        replies.push(self.event("track.started", json!({ "trackId": req.track_id })));
        replies.extend(events);
        Ok(replies)
    }

    fn on_track_cancel(&mut self, envelope: &Envelope) -> Result<Vec<Envelope>, ProtocolError> {
        self.require_session()?;
        let req: upap_proto::TrackCancel = envelope.parse_payload()?;
        let before = self.tracks.len();
        self.tracks.retain(|track| track.id != req.track_id);
        if self.tracks.len() == before {
            return Err(ProtocolError::Rejected {
                message: format!("track {} is not active", req.track_id),
            });
        }
        self.clear_source_channels_if_unused();
        self.apply();
        Ok(vec![
            Envelope::new(envelope.id.clone(), "ok", json!({})),
            self.event("track.cancelled", json!({ "trackId": req.track_id })),
        ])
    }

    fn on_channel_set(
        &mut self,
        envelope: &Envelope,
        stream: bool,
    ) -> Result<Vec<Envelope>, ProtocolError> {
        self.require_session()?;
        if stream && !self.capabilities.has_profile("stream") {
            return Err(ProtocolError::UnsupportedCapability {
                id: "stream".into(),
                message: "channel.stream is not declared".into(),
            });
        }
        let req: ChannelSet = envelope.parse_payload()?;
        let source = if stream {
            Source::Tracking
        } else {
            req.priority.unwrap_or(self.controller_source)
        };
        let mut events = Vec::new();
        for (channel, value) in req.values {
            let (resolved, degrade) = self.capabilities.resolve_channel(&channel)?;
            if let Some(rule) = degrade {
                events.push(self.event("degraded", json!({ "from": rule.from, "to": rule.to })));
            }
            let clamped = self
                .capabilities
                .channel(&resolved)
                .map(|decl| decl.clamp(value))
                .ok_or_else(|| ProtocolError::InvalidChannel {
                    id: resolved.clone(),
                })?;
            self.write_channel(source, &resolved, clamped);
        }
        self.apply();
        let mut replies = vec![Envelope::new(envelope.id.clone(), "ok", json!({}))];
        replies.extend(events);
        Ok(replies)
    }

    fn on_speech_set(&mut self, envelope: &Envelope) -> Result<Vec<Envelope>, ProtocolError> {
        self.require_session()?;
        let req: SpeechSet = envelope.parse_payload()?;
        if !self
            .capabilities
            .speech
            .states
            .iter()
            .any(|item| item == &req.state)
        {
            return Err(ProtocolError::Rejected {
                message: format!("speech state {} is not declared", req.state),
            });
        }
        self.speech = req.state.clone();
        if let Some(mouth_open) = req.mouth_open {
            if let Ok((channel, _)) = self.capabilities.resolve_channel("mouth.open") {
                let value = self
                    .capabilities
                    .channel(&channel)
                    .map(|decl| decl.clamp(mouth_open))
                    .unwrap_or(mouth_open);
                self.write_channel(Source::Tracking, &channel, value);
            }
        } else if req.state != "speaking" {
            if let Some(decl) = self.capabilities.channel("mouth.open") {
                self.write_channel(Source::Tracking, "mouth.open", decl.default);
            }
        }
        if let Some(mouth_form) = req.mouth_form {
            if let Ok((channel, _)) = self.capabilities.resolve_channel("mouth.form") {
                let value = self
                    .capabilities
                    .channel(&channel)
                    .map(|decl| decl.clamp(mouth_form))
                    .unwrap_or(mouth_form);
                self.write_channel(Source::Ai, &channel, value);
            }
        }
        self.apply();
        Ok(vec![
            Envelope::new(envelope.id.clone(), "ok", json!({ "state": self.speech })),
            self.event("speech.changed", json!({ "state": self.speech })),
        ])
    }

    fn interrupt(&mut self, scope: InterruptScope) -> Vec<Envelope> {
        let mut events = Vec::new();
        if matches!(scope, InterruptScope::All | InterruptScope::Actions) {
            events.extend(self.stop_action(true));
        }
        if matches!(scope, InterruptScope::All | InterruptScope::Tracks) {
            let ids: Vec<String> = self.tracks.iter().map(|track| track.id.clone()).collect();
            self.tracks.clear();
            for id in ids {
                events.push(self.event("track.cancelled", json!({ "trackId": id })));
            }
        }
        if matches!(scope, InterruptScope::All | InterruptScope::Speech) {
            self.speech = "idle".into();
            if let Some(decl) = self.capabilities.channel("mouth.open") {
                self.write_channel(Source::Tracking, "mouth.open", decl.default);
            }
            events.push(self.event("speech.changed", json!({ "state": "idle" })));
        }
        if matches!(scope, InterruptScope::All) {
            self.layers.remove(&Source::Manual);
            self.layers.remove(&Source::Ai);
            self.layers.remove(&Source::Tracking);
        }
        self.clear_source_channels_if_unused();
        events
    }

    fn stop_action(&mut self, interrupted: bool) -> Vec<Envelope> {
        let Some(action) = self.action.take() else {
            return Vec::new();
        };
        self.backend.stop_native_action();
        if let Some(layer) = self.layers.get_mut(&action.source) {
            for channel in ["head.pitch", "head.yaw", "head.roll"] {
                layer.remove(channel);
            }
        }
        let name = if interrupted {
            "action.interrupted"
        } else {
            "action.finished"
        };
        vec![self.event(name, json!({ "action": action.id }))]
    }

    fn advance_action(&mut self) -> Vec<Envelope> {
        let Some(action) = self.action.clone() else {
            return Vec::new();
        };
        if !action.kind_oneshot {
            return Vec::new();
        }
        let elapsed = self.now_ms.saturating_sub(action.started_ms);
        if elapsed >= action.duration_ms {
            return self.stop_action(false);
        }
        self.write_action_pose(&action.id, action.source, elapsed);
        Vec::new()
    }

    fn advance_tracks(&mut self) -> Vec<Envelope> {
        self.sample_tracks();
        let mut events = Vec::new();
        let finished: Vec<String> = self
            .tracks
            .iter()
            .filter(|track| self.now_ms.saturating_sub(track.started_ms) >= track.duration_ms)
            .map(|track| track.id.clone())
            .collect();
        self.tracks
            .retain(|track| self.now_ms.saturating_sub(track.started_ms) < track.duration_ms);
        for id in finished {
            events.push(self.event("track.finished", json!({ "trackId": id })));
        }
        if !events.is_empty() {
            self.clear_source_channels_if_unused();
        }
        events
    }

    fn sample_tracks(&mut self) {
        let tracks = self.tracks.clone();
        for track in tracks {
            let elapsed = self.now_ms.saturating_sub(track.started_ms);
            let mut by_channel: BTreeMap<String, Vec<&TrackKey>> = BTreeMap::new();
            for key in &track.keys {
                by_channel.entry(key.channel.clone()).or_default().push(key);
            }
            for (channel, mut keys) in by_channel {
                keys.sort_by_key(|key| key.t_ms);
                let value = sample_keys(&keys, elapsed);
                self.write_channel(track.source, &channel, value);
            }
        }
    }

    fn write_action_pose(&mut self, action: &str, source: Source, elapsed: u64) {
        let t = elapsed as f32;
        match action {
            "nod" => {
                let pitch = if t < 300.0 {
                    -12.0 * (t / 300.0)
                } else {
                    -12.0 * (1.0 - (t - 300.0) / 300.0)
                };
                self.write_channel(source, "head.pitch", pitch);
            }
            "shake" => {
                let yaw = (t / 700.0 * std::f32::consts::TAU * 2.0).sin() * 14.0;
                self.write_channel(source, "head.yaw", yaw);
            }
            "wave" => {
                let roll = (t / 200.0).sin() * 10.0;
                self.write_channel(source, "head.roll", roll);
            }
            "bow" => {
                let pitch = if t < 450.0 {
                    18.0 * (t / 450.0)
                } else {
                    18.0 * (1.0 - (t - 450.0) / 450.0)
                };
                self.write_channel(source, "head.pitch", pitch);
            }
            _ => {}
        }
    }

    fn write_expression(&mut self, expression: &str, source: Source) {
        let form = match expression {
            "expression.happy" => 0.8,
            "expression.sad" => -0.6,
            "expression.angry" => -0.4,
            "expression.surprised" => 0.2,
            "expression.shy" => 0.4,
            _ => 0.0,
        };
        if self.capabilities.channel("mouth.form").is_some() {
            self.write_channel(source, "mouth.form", form);
        }
        if expression == "expression.surprised" {
            if self.capabilities.channel("eye.open").is_some() {
                self.write_channel(source, "eye.open", 1.0);
            }
            if self.capabilities.channel("eye.left.open").is_some() {
                self.write_channel(source, "eye.left.open", 1.0);
            }
            if self.capabilities.channel("eye.right.open").is_some() {
                self.write_channel(source, "eye.right.open", 1.0);
            }
        }
    }

    fn apply_idle(&mut self) {
        let blink = if self.blink_phase_ms % 3200 < 120 {
            0.05
        } else {
            1.0
        };
        if !self.higher_layer_owns_eyes() {
            if self.capabilities.channel("eye.left.open").is_some() {
                self.write_channel(Source::Idle, "eye.left.open", blink);
            }
            if self.capabilities.channel("eye.right.open").is_some() {
                self.write_channel(Source::Idle, "eye.right.open", blink);
            }
            if self.capabilities.channel("eye.open").is_some() {
                self.write_channel(Source::Idle, "eye.open", blink);
            }
        }
        if self.capabilities.channel("head.pitch").is_some() {
            let breath = ((self.now_ms as f32) / 900.0).sin() * 1.2;
            self.write_channel(Source::Idle, "head.pitch", breath);
        }
    }

    fn higher_layer_owns_eyes(&self) -> bool {
        for channel in ["eye.left.open", "eye.right.open", "eye.open"] {
            for source in [Source::Tracking, Source::Ai, Source::Manual] {
                if self
                    .layers
                    .get(&source)
                    .and_then(|layer| layer.get(channel))
                    .is_some()
                {
                    return true;
                }
            }
        }
        false
    }

    fn write_channel(&mut self, source: Source, channel: &str, value: f32) {
        self.layers
            .entry(source)
            .or_default()
            .insert(channel.to_string(), LayerWrite { value });
    }

    fn resolved_channels(&self) -> (BTreeMap<String, f32>, BTreeMap<String, Source>) {
        let mut channels = BTreeMap::new();
        let mut owners = BTreeMap::new();
        for decl in &self.capabilities.channels {
            let mut chosen = decl.default;
            let mut owner = Source::Idle;
            for source in [Source::Idle, Source::Tracking, Source::Ai, Source::Manual] {
                if let Some(write) = self
                    .layers
                    .get(&source)
                    .and_then(|layer| layer.get(&decl.id))
                {
                    chosen = write.value;
                    owner = source;
                }
            }
            channels.insert(decl.id.clone(), chosen);
            owners.insert(decl.id.clone(), owner);
        }
        (channels, owners)
    }

    fn apply(&mut self) {
        let (channels, _) = self.resolved_channels();
        let pose = Pose {
            channels,
            expression: self.action.as_ref().and_then(|action| {
                if action.id.starts_with("expression.") {
                    Some(action.id.clone())
                } else {
                    None
                }
            }),
            action: self.action.as_ref().map(|action| action.id.clone()),
        };
        self.backend.apply_pose(&pose);
    }

    fn reset_defaults(&mut self) {
        let defaults: Vec<(String, f32)> = self
            .capabilities
            .channels
            .iter()
            .map(|decl| (decl.id.clone(), decl.default))
            .collect();
        for (id, default) in defaults {
            self.write_channel(Source::Idle, &id, default);
        }
    }

    fn clear_source_channels_if_unused(&mut self) {
        let active_sources: Vec<Source> = self
            .tracks
            .iter()
            .map(|track| track.source)
            .chain(self.action.iter().map(|action| action.source))
            .collect();
        for source in [Source::Manual, Source::Ai, Source::Tracking] {
            if !active_sources.contains(&source) {
                if let Some(layer) = self.layers.get_mut(&source) {
                    layer.retain(|channel, _| channel == "mouth.form" || channel == "mouth.open");
                }
            }
        }
    }

    fn require_session(&self) -> Result<(), ProtocolError> {
        if self.session_id.is_some() {
            Ok(())
        } else {
            Err(ProtocolError::SessionRequired)
        }
    }

    fn event(&mut self, name: &str, data: Value) -> Envelope {
        self.event_seq += 1;
        Envelope::new(
            format!("evt-{}", self.event_seq),
            "event",
            serde_json::to_value(EventPayload {
                name: name.to_string(),
                data,
            })
            .unwrap(),
        )
    }
}

fn sample_keys(keys: &[&TrackKey], elapsed: u64) -> f32 {
    if keys.is_empty() {
        return 0.0;
    }
    if elapsed <= keys[0].t_ms {
        return keys[0].value;
    }
    for pair in keys.windows(2) {
        let start = pair[0];
        let end = pair[1];
        if elapsed <= end.t_ms {
            let span = (end.t_ms.saturating_sub(start.t_ms)).max(1) as f32;
            let t = (elapsed.saturating_sub(start.t_ms) as f32) / span;
            let eased = end.ease.apply(t);
            return start.value + (end.value - start.value) * eased;
        }
    }
    keys.last().unwrap().value
}
