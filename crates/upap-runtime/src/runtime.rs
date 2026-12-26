use crate::backend::{Pose, PuppetBackend};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use upap_proto::vocab;
use upap_proto::{
    ActionPlay, ActionStop, Capabilities, ChannelSet, Envelope, EventPayload, Hello, Interrupt,
    InterruptScope, ProtocolError, Source, SpeechFlags, SpeechSet, StateSnapshot, StreamAck,
    TrackKey, TrackSubmit, Welcome, PROTOCOL, VERSION,
};
use uuid::Uuid;

const LOCAL_CONNECTION: &str = "local";
const IDLE_CONNECTION: &str = "idle";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WriteKind {
    Hold,
    Transient,
}

#[derive(Debug, Clone)]
struct LayerWrite {
    value: f32,
    connection: String,
    seq: u64,
}

#[derive(Debug, Clone, Default)]
struct ChannelSlot {
    hold: Option<LayerWrite>,
    transient: Option<LayerWrite>,
}

impl ChannelSlot {
    fn visible(&self) -> Option<&LayerWrite> {
        self.transient.as_ref().or(self.hold.as_ref())
    }
}

#[derive(Debug, Clone)]
struct Session {
    source: Source,
    used_ids: HashSet<String>,
}

#[derive(Debug, Clone)]
struct ActiveAction {
    id: String,
    source: Source,
    connection: String,
    started_ms: u64,
    duration_ms: u64,
    kind_oneshot: bool,
    interruptible: bool,
}

#[derive(Debug, Clone)]
struct ActiveTrack {
    id: String,
    source: Source,
    connection: String,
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
    sessions: HashMap<String, Session>,
    current_connection: String,
    layers: HashMap<Source, BTreeMap<String, ChannelSlot>>,
    action: Option<ActiveAction>,
    tracks: Vec<ActiveTrack>,
    speech: String,
    speech_flags: SpeechFlags,
    blink_phase_ms: u64,
    event_seq: u64,
    write_seq: u64,
    stream_clock: HashMap<String, (u64, u64)>,
}

impl Runtime {
    pub fn new(backend: Box<dyn PuppetBackend>) -> Self {
        let capabilities = backend.capabilities();
        let mut runtime = Self {
            backend,
            capabilities,
            now_ms: 0,
            sessions: HashMap::new(),
            current_connection: LOCAL_CONNECTION.into(),
            layers: HashMap::new(),
            action: None,
            tracks: Vec::new(),
            speech: "idle".into(),
            speech_flags: SpeechFlags::default(),
            blink_phase_ms: 0,
            event_seq: 0,
            write_seq: 0,
            stream_clock: HashMap::new(),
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

    pub fn session_count(&self) -> usize {
        self.sessions.len()
    }

    pub fn snapshot(&self) -> StateSnapshot {
        let (channels, owners) = self.resolved_channels();
        StateSnapshot {
            speech: self.speech.clone(),
            speech_flags: self.speech_flags.clone(),
            action: self.action.as_ref().map(|item| item.id.clone()),
            tracks: self.tracks.iter().map(|item| item.id.clone()).collect(),
            channels,
            owners: owners
                .into_iter()
                .map(|(k, v)| (k, v.as_str().to_string()))
                .collect(),
        }
    }

    pub fn replace_backend(&mut self, backend: Box<dyn PuppetBackend>) -> Vec<Envelope> {
        let _ = self.interrupt(InterruptScope::All);
        self.backend = backend;
        self.capabilities = self.backend.capabilities();
        self.layers.clear();
        self.stream_clock.clear();
        self.reset_defaults();
        self.apply();
        vec![self.event(
            "puppet.changed",
            json!({ "puppetId": self.capabilities.puppet.id }),
        )]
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
        self.handle_on(LOCAL_CONNECTION, envelope)
    }

    pub fn handle_on(&mut self, connection: &str, envelope: Envelope) -> HandleResult {
        self.current_connection = connection.to_string();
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

    pub fn disconnect(&mut self, connection: &str) -> Vec<Envelope> {
        self.current_connection = connection.to_string();
        let Some(_) = self.sessions.remove(connection) else {
            return Vec::new();
        };
        self.drop_connection_writes(connection);
        let mut events = Vec::new();
        if self
            .action
            .as_ref()
            .is_some_and(|action| action.connection == connection)
        {
            events.extend(self.stop_action(true));
        }
        let cancelled: Vec<String> = self
            .tracks
            .iter()
            .filter(|track| track.connection == connection)
            .map(|track| track.id.clone())
            .collect();
        self.tracks.retain(|track| track.connection != connection);
        for id in cancelled {
            events.push(self.event("track.cancelled", json!({ "trackId": id })));
        }
        if self.sessions.is_empty() {
            events.extend(self.interrupt(InterruptScope::All));
        }
        self.apply();
        events
    }

    fn dispatch(&mut self, envelope: &Envelope) -> Result<Vec<Envelope>, ProtocolError> {
        if envelope.v != 1 {
            return Err(ProtocolError::InvalidMessage {
                message: format!("unsupported envelope version {}", envelope.v),
            });
        }
        if envelope.ty != "hello" {
            self.remember_id(&envelope.id)?;
        }
        match envelope.ty.as_str() {
            "hello" => self.on_hello(envelope),
            "bye" => {
                self.require_session()?;
                let connection = self.current_connection.clone();
                let events = self.disconnect(&connection);
                let mut replies = vec![Envelope::new(envelope.id.clone(), "ok", json!({}))];
                replies.extend(events);
                Ok(replies)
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
        if hello.version != VERSION {
            return Err(ProtocolError::Rejected {
                message: format!("unsupported version {}", hello.version),
            });
        }
        if hello.role != "controller" {
            return Err(ProtocolError::Rejected {
                message: format!("unsupported role {}", hello.role),
            });
        }
        let session_id = Uuid::new_v4().to_string();
        let mut used_ids = HashSet::new();
        used_ids.insert(envelope.id.clone());
        self.sessions.insert(
            self.current_connection.clone(),
            Session {
                source: hello.source,
                used_ids,
            },
        );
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
        let (resolved, degrade) = self.capabilities.resolve_action(&req.action)?;
        let decl = self
            .capabilities
            .action(&resolved)
            .cloned()
            .ok_or_else(|| ProtocolError::InvalidAction {
                id: req.action.clone(),
            })?;
        if let Some(current) = &self.action {
            if !req.interrupt {
                return Err(ProtocolError::conflict("another action is active"));
            }
            if !current.interruptible {
                return Err(ProtocolError::conflict(
                    "current action is not interruptible",
                ));
            }
        }
        let mut replies = Vec::new();
        if let Some(rule) = degrade {
            replies.push(self.event(
                "degraded",
                json!({ "from": rule.from, "to": rule.to, "action": req.action }),
            ));
        }
        if self.action.is_some() {
            replies.extend(self.stop_action(true));
        }
        let source = req.priority.unwrap_or(self.controller_source());
        self.backend.play_native_action(&decl.id);
        if decl.id.starts_with("expression.") {
            self.write_expression(&decl.id, source);
        } else if decl.id != "idle" {
            self.write_action_pose(&decl.id, source, 0);
        }
        self.action = Some(ActiveAction {
            id: decl.id.clone(),
            source,
            connection: self.current_connection.clone(),
            started_ms: self.now_ms,
            duration_ms: decl.duration_ms,
            kind_oneshot: matches!(decl.kind, upap_proto::ActionKind::Oneshot),
            interruptible: decl.interruptible,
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
        if !self.capabilities.derive.allowed {
            return Err(ProtocolError::UnsupportedCapability {
                id: "derive".into(),
                message: "derived tracks are not declared".into(),
            });
        }
        for mut key in req.keys {
            let (resolved, degrade) = self.capabilities.resolve_channel(&key.channel)?;
            if !self.capabilities.allows_derive_channel(&resolved) {
                return Err(ProtocolError::UnsupportedCapability {
                    id: resolved,
                    message: "channel is not allowed for derived tracks".into(),
                });
            }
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
        if let Some(group) = mutex_conflict_in_track(&self.capabilities, &keys) {
            return Err(ProtocolError::mutex_conflict(&group));
        }
        let duration_ms = keys.iter().map(|key| key.t_ms).max().unwrap_or(0);
        let source = req.priority.unwrap_or(self.controller_source());
        self.tracks.retain(|track| track.id != req.track_id);
        self.tracks.push(ActiveTrack {
            id: req.track_id.clone(),
            source,
            connection: self.current_connection.clone(),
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
        self.clear_transient_if_unused();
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
        if stream && self.stream_sample_is_stale(&req) {
            return Ok(self.stream_replies(envelope, Vec::new()));
        }
        let source = if stream {
            Source::Tracking
        } else {
            req.priority.unwrap_or(self.controller_source())
        };
        let mut events = Vec::new();
        let mut writes = Vec::new();
        for (channel, value) in &req.values {
            let (resolved, degrade) = self.capabilities.resolve_channel(channel)?;
            if let Some(rule) = degrade {
                events.push(self.event("degraded", json!({ "from": rule.from, "to": rule.to })));
            }
            let clamped = self
                .capabilities
                .channel(&resolved)
                .map(|decl| decl.clamp(*value))
                .ok_or_else(|| ProtocolError::InvalidChannel {
                    id: resolved.clone(),
                })?;
            writes.push((resolved, clamped));
        }
        let resolved_ids: Vec<&str> = writes.iter().map(|(channel, _)| channel.as_str()).collect();
        if let Some(group) = self.capabilities.mutex_conflict(resolved_ids) {
            return Err(ProtocolError::mutex_conflict(&group));
        }
        for (channel, value) in writes {
            self.write_channel(source, &channel, value, WriteKind::Hold);
        }
        if stream {
            self.remember_stream_sample(&req);
        }
        self.apply();
        Ok(self.stream_replies(envelope, events))
    }

    fn stream_sample_is_stale(&self, req: &ChannelSet) -> bool {
        let Some((last_seq, last_clock)) = self.stream_clock.get(&self.current_connection) else {
            return false;
        };
        if let Some(seq) = req.seq {
            if seq <= *last_seq {
                return true;
            }
        }
        if let Some(clock_ms) = req.clock_ms {
            if clock_ms < *last_clock {
                return true;
            }
        }
        false
    }

    fn remember_stream_sample(&mut self, req: &ChannelSet) {
        let entry = self
            .stream_clock
            .entry(self.current_connection.clone())
            .or_insert((0, 0));
        if let Some(seq) = req.seq {
            entry.0 = seq;
        }
        if let Some(clock_ms) = req.clock_ms {
            entry.1 = clock_ms;
        }
    }

    fn stream_replies(&self, envelope: &Envelope, events: Vec<Envelope>) -> Vec<Envelope> {
        let mut replies = Vec::new();
        if envelope.ty != "channel.stream" || self.capabilities.stream_ack == StreamAck::Ok {
            replies.push(Envelope::new(envelope.id.clone(), "ok", json!({})));
        }
        replies.extend(events);
        replies
    }

    fn on_speech_set(&mut self, envelope: &Envelope) -> Result<Vec<Envelope>, ProtocolError> {
        self.require_session()?;
        let req: SpeechSet = envelope.parse_payload()?;
        let flags_present = req.listening.is_some()
            || req.thinking.is_some()
            || req.speaking.is_some()
            || req.backchannel.is_some();
        if let Some(state) = req.state.as_deref() {
            if !self
                .capabilities
                .speech
                .states
                .iter()
                .any(|item| item == state)
            {
                return Err(ProtocolError::Rejected {
                    message: format!("speech state {state} is not declared"),
                });
            }
            if !flags_present {
                self.speech_flags = SpeechFlags::from_state(state);
            }
        } else if !flags_present && req.mouth_open.is_none() && req.mouth_form.is_none() {
            return Err(ProtocolError::InvalidMessage {
                message: "speech.set needs a state, flags, or mouth sample".into(),
            });
        }
        if let Some(listening) = req.listening {
            self.speech_flags.listening = listening;
        }
        if let Some(thinking) = req.thinking {
            self.speech_flags.thinking = thinking;
        }
        if let Some(speaking) = req.speaking {
            self.speech_flags.speaking = speaking;
        }
        if let Some(backchannel) = req.backchannel {
            self.speech_flags.backchannel = backchannel;
        }
        if req.state.is_none() || flags_present {
            self.speech = self.speech_flags.legacy_state().into();
        } else if let Some(state) = req.state {
            self.speech = state;
        }
        let lipsync = self.lipsync_source();
        if let Some(mouth_open) = req.mouth_open {
            if let Ok((channel, _)) = self.capabilities.resolve_channel("mouth.open") {
                let value = self
                    .capabilities
                    .channel(&channel)
                    .map(|decl| decl.clamp(mouth_open))
                    .unwrap_or(mouth_open);
                self.write_channel(lipsync, &channel, value, WriteKind::Hold);
            }
        }
        if let Some(mouth_form) = req.mouth_form {
            if let Ok((channel, _)) = self.capabilities.resolve_channel("mouth.form") {
                let value = self
                    .capabilities
                    .channel(&channel)
                    .map(|decl| decl.clamp(mouth_form))
                    .unwrap_or(mouth_form);
                self.write_channel(lipsync, &channel, value, WriteKind::Hold);
            }
        }
        self.apply();
        Ok(vec![
            Envelope::new(
                envelope.id.clone(),
                "ok",
                json!({ "state": self.speech, "speechFlags": self.speech_flags }),
            ),
            self.event(
                "speech.changed",
                json!({ "state": self.speech, "speechFlags": self.speech_flags }),
            ),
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
        if matches!(scope, InterruptScope::Backchannel) {
            self.speech_flags.backchannel = false;
            self.speech = self.speech_flags.legacy_state().into();
            events.push(self.event(
                "speech.changed",
                json!({ "state": self.speech, "speechFlags": self.speech_flags }),
            ));
        }
        if matches!(scope, InterruptScope::All | InterruptScope::Speech) {
            self.speech = "idle".into();
            self.speech_flags = SpeechFlags::default();
            self.reset_mouth_channels();
            self.stream_clock.clear();
            events.push(self.event(
                "speech.changed",
                json!({ "state": "idle", "speechFlags": self.speech_flags }),
            ));
        }
        if matches!(scope, InterruptScope::All) {
            self.layers.remove(&Source::Manual);
            self.layers.remove(&Source::Ai);
            self.layers.remove(&Source::Tracking);
        }
        self.clear_transient_if_unused();
        events
    }

    fn stop_action(&mut self, interrupted: bool) -> Vec<Envelope> {
        let Some(action) = self.action.take() else {
            return Vec::new();
        };
        self.backend.stop_native_action();
        self.drop_transient_channels(
            action.source,
            &action.connection,
            &["head.pitch", "head.yaw", "head.roll"],
        );
        if action.id.starts_with("expression.") {
            self.drop_transient_channels(
                action.source,
                &action.connection,
                &[
                    "mouth.form",
                    "eye.open",
                    "eye.left.open",
                    "eye.right.open",
                    "mouth.open",
                ],
            );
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
        self.current_connection = action.connection.clone();
        self.write_action_pose(&action.id, action.source, elapsed);
        Vec::new()
    }

    fn advance_tracks(&mut self) -> Vec<Envelope> {
        self.sample_tracks();
        let mut events = Vec::new();
        let finished: Vec<ActiveTrack> = self
            .tracks
            .iter()
            .filter(|track| self.now_ms.saturating_sub(track.started_ms) >= track.duration_ms)
            .cloned()
            .collect();
        self.tracks
            .retain(|track| self.now_ms.saturating_sub(track.started_ms) < track.duration_ms);
        for track in finished {
            let channels: Vec<String> = track.keys.iter().map(|key| key.channel.clone()).collect();
            let channel_refs: Vec<&str> = channels.iter().map(String::as_str).collect();
            self.drop_transient_channels(track.source, &track.connection, &channel_refs);
            events.push(self.event("track.finished", json!({ "trackId": track.id })));
        }
        if !events.is_empty() {
            self.clear_transient_if_unused();
        }
        events
    }

    fn sample_tracks(&mut self) {
        let tracks = self.tracks.clone();
        for track in tracks {
            self.current_connection = track.connection.clone();
            let elapsed = self.now_ms.saturating_sub(track.started_ms);
            let mut by_channel: BTreeMap<String, Vec<&TrackKey>> = BTreeMap::new();
            for key in &track.keys {
                by_channel.entry(key.channel.clone()).or_default().push(key);
            }
            for (channel, mut keys) in by_channel {
                keys.sort_by_key(|key| key.t_ms);
                let value = sample_keys(&keys, elapsed);
                self.write_channel(track.source, &channel, value, WriteKind::Transient);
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
                self.write_channel(source, "head.pitch", pitch, WriteKind::Transient);
            }
            "shake" => {
                let yaw = (t / 700.0 * std::f32::consts::TAU * 2.0).sin() * 14.0;
                self.write_channel(source, "head.yaw", yaw, WriteKind::Transient);
            }
            "wave" => {
                let roll = (t / 200.0).sin() * 10.0;
                self.write_channel(source, "head.roll", roll, WriteKind::Transient);
            }
            "bow" => {
                let pitch = if t < 450.0 {
                    18.0 * (t / 450.0)
                } else {
                    18.0 * (1.0 - (t - 450.0) / 450.0)
                };
                self.write_channel(source, "head.pitch", pitch, WriteKind::Transient);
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
            self.write_channel(source, "mouth.form", form, WriteKind::Transient);
        }
        if expression == "expression.surprised" {
            if self.capabilities.channel("eye.open").is_some() {
                self.write_channel(source, "eye.open", 1.0, WriteKind::Transient);
            }
            if self.capabilities.channel("eye.left.open").is_some() {
                self.write_channel(source, "eye.left.open", 1.0, WriteKind::Transient);
            }
            if self.capabilities.channel("eye.right.open").is_some() {
                self.write_channel(source, "eye.right.open", 1.0, WriteKind::Transient);
            }
            if self.capabilities.channel("mouth.open").is_some() {
                self.write_channel(source, "mouth.open", 0.55, WriteKind::Transient);
            }
        }
        if expression == "expression.sad" && self.capabilities.channel("eye.open").is_some() {
            self.write_channel(source, "eye.open", 0.7, WriteKind::Transient);
        }
    }

    fn reset_mouth_channels(&mut self) {
        let previous = self.current_connection.clone();
        self.current_connection = IDLE_CONNECTION.into();
        for channel in vocab::MOUTH_CHANNELS {
            for source in [Source::Idle, Source::Tracking, Source::Ai, Source::Manual] {
                if let Some(layer) = self.layers.get_mut(&source) {
                    layer.remove(*channel);
                }
            }
            if let Some(decl) = self.capabilities.channel(channel) {
                self.write_channel(Source::Idle, channel, decl.default, WriteKind::Hold);
            }
        }
        self.current_connection = previous;
    }

    fn apply_idle(&mut self) {
        let previous = self.current_connection.clone();
        self.current_connection = IDLE_CONNECTION.into();
        let blink = if self.blink_phase_ms % 3200 < 120 {
            0.05
        } else {
            1.0
        };
        let local_blink = self
            .capabilities
            .local_motion
            .iter()
            .any(|item| item == "blink");
        let local_breath = self
            .capabilities
            .local_motion
            .iter()
            .any(|item| item == "breath");
        if local_blink && !self.higher_layer_owns_eyes() {
            if self.capabilities.channel("eye.left.open").is_some() {
                self.write_channel(Source::Idle, "eye.left.open", blink, WriteKind::Transient);
            }
            if self.capabilities.channel("eye.right.open").is_some() {
                self.write_channel(Source::Idle, "eye.right.open", blink, WriteKind::Transient);
            }
            if self.capabilities.channel("eye.open").is_some() {
                self.write_channel(Source::Idle, "eye.open", blink, WriteKind::Transient);
            }
        }
        if local_breath && self.capabilities.channel("head.pitch").is_some() {
            let breath = ((self.now_ms as f32) / 900.0).sin() * 1.2;
            self.write_channel(Source::Idle, "head.pitch", breath, WriteKind::Transient);
        }
        self.current_connection = previous;
    }

    fn higher_layer_owns_eyes(&self) -> bool {
        for channel in ["eye.left.open", "eye.right.open", "eye.open"] {
            for source in [Source::Tracking, Source::Ai, Source::Manual] {
                if self
                    .layers
                    .get(&source)
                    .and_then(|layer| layer.get(channel))
                    .and_then(ChannelSlot::visible)
                    .is_some()
                {
                    return true;
                }
            }
        }
        false
    }

    fn write_channel(&mut self, source: Source, channel: &str, value: f32, kind: WriteKind) {
        self.write_seq += 1;
        let incoming = LayerWrite {
            value,
            connection: self.current_connection.clone(),
            seq: self.write_seq,
        };
        let slot = self
            .layers
            .entry(source)
            .or_default()
            .entry(channel.to_string())
            .or_default();
        match kind {
            WriteKind::Hold => slot.hold = Some(incoming),
            WriteKind::Transient => slot.transient = Some(incoming),
        }
        self.release_mutex_siblings(source, channel);
    }

    fn release_mutex_siblings(&mut self, source: Source, channel: &str) {
        let Some(group) = self.capabilities.mutex_group_for_channel(channel).cloned() else {
            return;
        };
        if let Some(layer) = self.layers.get_mut(&source) {
            for sibling in group.channels {
                if sibling != channel {
                    layer.remove(&sibling);
                }
            }
        }
    }

    fn resolved_channels(&self) -> (BTreeMap<String, f32>, BTreeMap<String, Source>) {
        let mut channels = BTreeMap::new();
        let mut owners = BTreeMap::new();
        let mut seqs = BTreeMap::new();
        for decl in &self.capabilities.channels {
            let mut chosen = decl.default;
            let mut owner = Source::Idle;
            let mut best_seq = 0;
            for source in [Source::Idle, Source::Tracking, Source::Ai, Source::Manual] {
                if let Some(write) = self
                    .layers
                    .get(&source)
                    .and_then(|layer| layer.get(&decl.id))
                    .and_then(ChannelSlot::visible)
                {
                    if source > owner || (source == owner && write.seq >= best_seq) {
                        chosen = write.value;
                        owner = source;
                        best_seq = write.seq;
                    }
                }
            }
            channels.insert(decl.id.clone(), chosen);
            owners.insert(decl.id.clone(), owner);
            seqs.insert(decl.id.clone(), best_seq);
        }
        self.mask_mutex_losers(&mut channels, &mut owners, &seqs);
        (channels, owners)
    }

    fn mask_mutex_losers(
        &self,
        channels: &mut BTreeMap<String, f32>,
        owners: &mut BTreeMap<String, Source>,
        seqs: &BTreeMap<String, u64>,
    ) {
        for group in &self.capabilities.mutex_groups {
            let mut winner: Option<(String, Source, u64)> = None;
            for channel in &group.channels {
                let owner = owners.get(channel).copied().unwrap_or(Source::Idle);
                if owner == Source::Idle {
                    continue;
                }
                let seq = seqs.get(channel).copied().unwrap_or(0);
                let better = match &winner {
                    None => true,
                    Some((_, best_owner, best_seq)) => {
                        owner > *best_owner || (owner == *best_owner && seq >= *best_seq)
                    }
                };
                if better {
                    winner = Some((channel.clone(), owner, seq));
                }
            }
            let Some((winner_channel, _, _)) = winner else {
                continue;
            };
            for channel in &group.channels {
                if channel == &winner_channel {
                    continue;
                }
                if owners.get(channel).copied().unwrap_or(Source::Idle) == Source::Idle {
                    continue;
                }
                if let Some(decl) = self.capabilities.channel(channel) {
                    channels.insert(channel.clone(), decl.default);
                    owners.insert(channel.clone(), Source::Idle);
                }
            }
        }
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
        let previous = self.current_connection.clone();
        self.current_connection = IDLE_CONNECTION.into();
        for (id, default) in defaults {
            self.write_channel(Source::Idle, &id, default, WriteKind::Hold);
        }
        self.current_connection = previous;
    }

    fn drop_transient_channels(&mut self, source: Source, connection: &str, channels: &[&str]) {
        if let Some(layer) = self.layers.get_mut(&source) {
            for channel in channels {
                if let Some(slot) = layer.get_mut(*channel) {
                    if slot
                        .transient
                        .as_ref()
                        .is_some_and(|write| write.connection == connection)
                    {
                        slot.transient = None;
                    }
                }
            }
            layer.retain(|_, slot| slot.visible().is_some());
        }
    }

    fn drop_connection_writes(&mut self, connection: &str) {
        for source in [Source::Manual, Source::Ai, Source::Tracking] {
            if let Some(layer) = self.layers.get_mut(&source) {
                for slot in layer.values_mut() {
                    if slot
                        .hold
                        .as_ref()
                        .is_some_and(|write| write.connection == connection)
                    {
                        slot.hold = None;
                    }
                    if slot
                        .transient
                        .as_ref()
                        .is_some_and(|write| write.connection == connection)
                    {
                        slot.transient = None;
                    }
                }
                layer.retain(|_, slot| slot.visible().is_some());
            }
        }
    }

    fn clear_transient_if_unused(&mut self) {
        let active: Vec<(Source, String)> = self
            .tracks
            .iter()
            .map(|track| (track.source, track.connection.clone()))
            .chain(
                self.action
                    .iter()
                    .map(|action| (action.source, action.connection.clone())),
            )
            .collect();
        for source in [Source::Manual, Source::Ai, Source::Tracking] {
            if let Some(layer) = self.layers.get_mut(&source) {
                for slot in layer.values_mut() {
                    let keep = slot.transient.as_ref().is_some_and(|write| {
                        active.iter().any(|(active_source, connection)| {
                            *active_source == source && connection == &write.connection
                        })
                    });
                    if !keep {
                        slot.transient = None;
                    }
                }
                layer.retain(|_, slot| slot.visible().is_some());
            }
        }
    }

    fn controller_source(&self) -> Source {
        self.sessions
            .get(&self.current_connection)
            .map(|session| session.source)
            .unwrap_or(Source::Ai)
    }

    fn lipsync_source(&self) -> Source {
        let source = self.controller_source();
        if source > Source::Tracking {
            source
        } else {
            Source::Tracking
        }
    }

    fn remember_id(&mut self, id: &str) -> Result<(), ProtocolError> {
        let Some(session) = self.sessions.get_mut(&self.current_connection) else {
            return Ok(());
        };
        if !session.used_ids.insert(id.to_string()) {
            return Err(ProtocolError::InvalidMessage {
                message: format!("duplicate message id {id}"),
            });
        }
        Ok(())
    }

    fn require_session(&self) -> Result<(), ProtocolError> {
        if self.sessions.contains_key(&self.current_connection) {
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

fn mutex_conflict_in_track(
    capabilities: &upap_proto::Capabilities,
    keys: &[TrackKey],
) -> Option<upap_proto::MutexGroup> {
    let mut by_time: BTreeMap<u64, Vec<&str>> = BTreeMap::new();
    for key in keys {
        by_time
            .entry(key.t_ms)
            .or_default()
            .push(key.channel.as_str());
    }
    for channels in by_time.into_values() {
        if let Some(group) = capabilities.mutex_conflict(channels) {
            return Some(group);
        }
    }
    None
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
