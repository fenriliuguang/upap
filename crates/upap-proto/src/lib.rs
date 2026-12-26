//! UPAP v1 protocol types. This crate is the first executable description of the
//! Universal Puppetry Abstraction Protocol.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use thiserror::Error;

pub const PROTOCOL: &str = "upap";
pub const VERSION: &str = "1.0";
pub const ENVELOPE_VERSION: u32 = 1;
pub const DEFAULT_HOST: &str = "127.0.0.1";
pub const DEFAULT_PORT: u16 = 18765;
pub const WS_PATH: &str = "/upap/v1";

pub mod vocab {
    pub const ACTIONS: &[&str] = &["idle", "nod", "shake", "wave", "bow"];
    pub const EXPRESSIONS: &[&str] = &[
        "expression.neutral",
        "expression.happy",
        "expression.sad",
        "expression.angry",
        "expression.surprised",
        "expression.shy",
    ];
    pub const CHANNELS: &[&str] = &[
        "head.yaw",
        "head.pitch",
        "head.roll",
        "eye.left.open",
        "eye.right.open",
        "eye.open",
        "gaze.x",
        "gaze.y",
        "mouth.open",
        "mouth.form",
    ];
    pub const VISEMES: &[&str] = &["mouth.aa", "mouth.ih", "mouth.ou", "mouth.ee", "mouth.oh"];
    pub const SPEECH_STATES: &[&str] = &["idle", "listening", "thinking", "speaking"];
    pub const MOUTH_CHANNELS: &[&str] = &[
        "mouth.open",
        "mouth.form",
        "mouth.aa",
        "mouth.ih",
        "mouth.ou",
        "mouth.ee",
        "mouth.oh",
    ];
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default,
)]
#[serde(rename_all = "camelCase")]
pub enum Source {
    Idle,
    Tracking,
    #[default]
    Ai,
    Manual,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Tracking => "tracking",
            Self::Ai => "ai",
            Self::Manual => "manual",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ActionKind {
    Oneshot,
    State,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Ease {
    #[default]
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
}

impl Ease {
    pub fn apply(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::EaseIn => t * t,
            Self::EaseOut => 1.0 - (1.0 - t) * (1.0 - t),
            Self::EaseInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum InterruptScope {
    #[default]
    All,
    Actions,
    Tracks,
    Speech,
    Backchannel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Envelope {
    pub v: u32,
    pub id: String,
    #[serde(rename = "type")]
    pub ty: String,
    #[serde(default)]
    pub ts: u64,
    #[serde(default)]
    pub payload: Value,
}

impl Envelope {
    pub fn new(id: impl Into<String>, ty: impl Into<String>, payload: Value) -> Self {
        Self {
            v: ENVELOPE_VERSION,
            id: id.into(),
            ty: ty.into(),
            ts: 0,
            payload,
        }
    }

    pub fn parse_payload<T: for<'de> Deserialize<'de>>(&self) -> Result<T, ProtocolError> {
        serde_json::from_value(self.payload.clone()).map_err(|err| ProtocolError::InvalidMessage {
            message: err.to_string(),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hello {
    pub role: String,
    pub protocol: String,
    pub version: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub source: Source,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Welcome {
    pub session_id: String,
    pub puppet_id: String,
    pub protocol: String,
    pub version: String,
    pub capabilities: Capabilities,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum StreamAck {
    #[default]
    Ok,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeriveDecl {
    #[serde(default = "default_true")]
    pub allowed: bool,
    #[serde(default)]
    pub channels: Vec<String>,
}

impl Default for DeriveDecl {
    fn default() -> Self {
        Self {
            allowed: true,
            channels: Vec::new(),
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    pub puppet: PuppetInfo,
    pub actions: Vec<ActionDecl>,
    pub channels: Vec<ChannelDecl>,
    pub speech: SpeechDecl,
    #[serde(default)]
    pub degrade: Vec<DegradeRule>,
    #[serde(default)]
    pub mutex_groups: Vec<MutexGroup>,
    #[serde(default)]
    pub extensions: Vec<String>,
    #[serde(default)]
    pub derive: DeriveDecl,
    #[serde(default = "default_local_motion")]
    pub local_motion: Vec<String>,
    #[serde(default)]
    pub stream_ack: StreamAck,
}

impl Capabilities {
    pub fn action(&self, id: &str) -> Option<&ActionDecl> {
        self.actions.iter().find(|item| item.id == id)
    }

    pub fn channel(&self, id: &str) -> Option<&ChannelDecl> {
        self.channels.iter().find(|item| item.id == id)
    }

    pub fn has_profile(&self, profile: &str) -> bool {
        self.puppet.profiles.iter().any(|item| item == profile)
    }

    pub fn resolve_channel(
        &self,
        id: &str,
    ) -> Result<(String, Option<DegradeRule>), ProtocolError> {
        if self.channel(id).is_some() {
            return Ok((id.to_string(), None));
        }
        if let Some(rule) = self.degrade.iter().find(|rule| rule.from == id) {
            if self.channel(&rule.to).is_some() {
                return Ok((rule.to.clone(), Some(rule.clone())));
            }
        }
        Err(ProtocolError::UnsupportedCapability {
            id: id.to_string(),
            message: format!("channel {id} is not declared"),
        })
    }

    pub fn mutex_group_for_channel(&self, channel: &str) -> Option<&MutexGroup> {
        self.mutex_groups
            .iter()
            .find(|group| group.channels.iter().any(|item| item == channel))
    }

    pub fn mutex_conflict<'a>(
        &self,
        channels: impl IntoIterator<Item = &'a str>,
    ) -> Option<MutexGroup> {
        let mut seen: BTreeMap<&str, &str> = BTreeMap::new();
        for channel in channels {
            let Some(group) = self.mutex_group_for_channel(channel) else {
                continue;
            };
            if let Some(previous) = seen.get(group.id.as_str()) {
                if *previous != channel {
                    return Some(group.clone());
                }
            } else {
                seen.insert(group.id.as_str(), channel);
            }
        }
        None
    }

    pub fn sync_mutex_groups(&mut self) {
        for group in &mut self.mutex_groups {
            group
                .channels
                .retain(|channel| self.channels.iter().any(|decl| decl.id == *channel));
            group.channels.sort();
            group.channels.dedup();
        }
        self.mutex_groups
            .retain(|group| group.channels.len() >= 2 && !group.id.is_empty());
    }

    pub fn sync_derive(&mut self) {
        if self.derive.channels.is_empty() {
            return;
        }
        self.derive
            .channels
            .retain(|channel| self.channels.iter().any(|decl| decl.id == *channel));
    }

    pub fn allows_derive_channel(&self, channel: &str) -> bool {
        if !self.derive.allowed {
            return false;
        }
        self.derive.channels.is_empty() || self.derive.channels.iter().any(|item| item == channel)
    }

    pub fn resolve_action(&self, id: &str) -> Result<(String, Option<DegradeRule>), ProtocolError> {
        if self.action(id).is_some() {
            return Ok((id.to_string(), None));
        }
        if let Some(action) = self
            .actions
            .iter()
            .find(|item| item.aliases.iter().any(|alias| alias == id))
        {
            return Ok((action.id.clone(), None));
        }
        if let Some(rule) = self.degrade.iter().find(|rule| rule.from == id) {
            if self.action(&rule.to).is_some() {
                return Ok((rule.to.clone(), Some(rule.clone())));
            }
        }
        Err(ProtocolError::UnsupportedCapability {
            id: id.to_string(),
            message: format!("action {id} is not declared"),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PuppetInfo {
    pub id: String,
    pub name: String,
    pub backend: String,
    pub profiles: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionDecl {
    pub id: String,
    pub kind: ActionKind,
    #[serde(default)]
    pub duration_ms: u64,
    #[serde(default)]
    pub channels: Vec<String>,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub intent: Vec<String>,
    #[serde(default = "default_true")]
    pub interruptible: bool,
    #[serde(default)]
    pub intensity: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelDecl {
    pub id: String,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub unit: String,
    #[serde(default)]
    pub description: String,
}

impl ChannelDecl {
    pub fn clamp(&self, value: f32) -> f32 {
        value.clamp(self.min, self.max)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeechDecl {
    pub states: Vec<String>,
    pub mouth: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DegradeRule {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MutexGroup {
    pub id: String,
    pub channels: Vec<String>,
}

pub fn viseme_mutex_group(capabilities: &Capabilities) -> Option<MutexGroup> {
    let channels: Vec<String> = vocab::VISEMES
        .iter()
        .filter(|id| capabilities.channel(id).is_some())
        .map(|id| (*id).to_string())
        .collect();
    if channels.len() >= 2 {
        Some(MutexGroup {
            id: "mouth.viseme".into(),
            channels,
        })
    } else {
        None
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionPlay {
    pub action: String,
    #[serde(default)]
    pub interrupt: bool,
    #[serde(default)]
    pub priority: Option<Source>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionStop {
    #[serde(default)]
    pub action: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Interrupt {
    #[serde(default)]
    pub scope: InterruptScope,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackSubmit {
    pub track_id: String,
    #[serde(default)]
    pub priority: Option<Source>,
    pub keys: Vec<TrackKey>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackKey {
    pub t_ms: u64,
    pub channel: String,
    pub value: f32,
    #[serde(default)]
    pub ease: Ease,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackCancel {
    pub track_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelSet {
    #[serde(default)]
    pub priority: Option<Source>,
    pub values: BTreeMap<String, f32>,
    #[serde(default)]
    pub seq: Option<u64>,
    #[serde(default)]
    pub clock_ms: Option<u64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeechFlags {
    #[serde(default)]
    pub listening: bool,
    #[serde(default)]
    pub thinking: bool,
    #[serde(default)]
    pub speaking: bool,
    #[serde(default)]
    pub backchannel: bool,
}

impl SpeechFlags {
    pub fn from_state(state: &str) -> Self {
        Self {
            listening: state == "listening",
            thinking: state == "thinking",
            speaking: state == "speaking",
            backchannel: false,
        }
    }

    pub fn legacy_state(&self) -> &'static str {
        if self.speaking {
            "speaking"
        } else if self.thinking {
            "thinking"
        } else if self.listening {
            "listening"
        } else {
            "idle"
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeechSet {
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default)]
    pub listening: Option<bool>,
    #[serde(default)]
    pub thinking: Option<bool>,
    #[serde(default)]
    pub speaking: Option<bool>,
    #[serde(default)]
    pub backchannel: Option<bool>,
    #[serde(default)]
    pub mouth_open: Option<f32>,
    #[serde(default)]
    pub mouth_form: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StateSnapshot {
    pub speech: String,
    #[serde(default)]
    pub speech_flags: SpeechFlags,
    pub action: Option<String>,
    pub tracks: Vec<String>,
    pub channels: BTreeMap<String, f32>,
    pub owners: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventPayload {
    pub name: String,
    #[serde(default)]
    pub data: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorPayload {
    pub code: String,
    pub message: String,
    #[serde(default)]
    pub details: Value,
}

#[derive(Debug, Error, Clone)]
pub enum ProtocolError {
    #[error("{message}")]
    InvalidMessage { message: String },
    #[error("unknown type {ty}")]
    UnknownType { ty: String },
    #[error("session required")]
    SessionRequired,
    #[error("{message}")]
    UnsupportedCapability { id: String, message: String },
    #[error("invalid channel {id}")]
    InvalidChannel { id: String },
    #[error("invalid action {id}")]
    InvalidAction { id: String },
    #[error("{message}")]
    Conflict { message: String, details: Value },
    #[error("{message}")]
    Rejected { message: String },
}

impl ProtocolError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidMessage { .. } => "invalid_message",
            Self::UnknownType { .. } => "unknown_type",
            Self::SessionRequired => "session_required",
            Self::UnsupportedCapability { .. } => "unsupported_capability",
            Self::InvalidChannel { .. } => "invalid_channel",
            Self::InvalidAction { .. } => "invalid_action",
            Self::Conflict { .. } => "conflict",
            Self::Rejected { .. } => "rejected",
        }
    }

    pub fn payload(&self) -> ErrorPayload {
        let details = match self {
            Self::UnknownType { ty } => json!({ "type": ty }),
            Self::UnsupportedCapability { id, .. }
            | Self::InvalidChannel { id }
            | Self::InvalidAction { id } => json!({ "id": id }),
            Self::Conflict { details, .. } => details.clone(),
            _ => json!({}),
        };
        ErrorPayload {
            code: self.code().to_string(),
            message: self.to_string(),
            details,
        }
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::Conflict {
            message: message.into(),
            details: json!({}),
        }
    }

    pub fn mutex_conflict(group: &MutexGroup) -> Self {
        Self::Conflict {
            message: format!(
                "mutex group {} allows only one channel in the same request",
                group.id
            ),
            details: json!({ "group": group.id, "channels": group.channels }),
        }
    }
}

fn channel_description(id: &str) -> &'static str {
    match id {
        "head.yaw" => "Turn the head left or right.",
        "head.pitch" => "Tilt the head up or down.",
        "head.roll" => "Tilt the head toward a shoulder.",
        "eye.left.open" => "Open or close the left eye.",
        "eye.right.open" => "Open or close the right eye.",
        "eye.open" => "Open or close both eyes together.",
        "gaze.x" => "Look left or right.",
        "gaze.y" => "Look up or down.",
        "mouth.open" => "Open the mouth for speech amplitude.",
        "mouth.form" => "Shape the mouth from frown to smile.",
        "mouth.aa" => "Viseme for an open ah mouth.",
        "mouth.ih" => "Viseme for a narrow ih mouth.",
        "mouth.ou" => "Viseme for a rounded ou mouth.",
        "mouth.ee" => "Viseme for a wide ee mouth.",
        "mouth.oh" => "Viseme for a rounded oh mouth.",
        _ => "",
    }
}

pub fn default_channel(id: &str) -> ChannelDecl {
    let description = channel_description(id).to_string();
    match id {
        "head.yaw" | "head.pitch" | "head.roll" => ChannelDecl {
            id: id.to_string(),
            min: -30.0,
            max: 30.0,
            default: 0.0,
            unit: "deg".into(),
            description,
        },
        "gaze.x" | "gaze.y" | "mouth.form" => ChannelDecl {
            id: id.to_string(),
            min: -1.0,
            max: 1.0,
            default: 0.0,
            unit: "norm".into(),
            description,
        },
        "mouth.open" => ChannelDecl {
            id: id.to_string(),
            min: 0.0,
            max: 1.0,
            default: 0.0,
            unit: "norm".into(),
            description,
        },
        id if vocab::VISEMES.contains(&id) => ChannelDecl {
            id: id.to_string(),
            min: 0.0,
            max: 1.0,
            default: 0.0,
            unit: "norm".into(),
            description,
        },
        _ => ChannelDecl {
            id: id.to_string(),
            min: 0.0,
            max: 1.0,
            default: if id.contains("open") { 1.0 } else { 0.0 },
            unit: "norm".into(),
            description,
        },
    }
}

struct ActionCopy<'a> {
    title: &'a str,
    description: &'a str,
    aliases: &'a [&'a str],
    intent: &'a [&'a str],
}

fn action_decl(
    id: &str,
    kind: ActionKind,
    duration_ms: u64,
    channels: Vec<String>,
    copy: ActionCopy<'_>,
) -> ActionDecl {
    ActionDecl {
        id: id.into(),
        kind,
        duration_ms,
        channels,
        title: copy.title.into(),
        description: copy.description.into(),
        aliases: copy
            .aliases
            .iter()
            .map(|item| (*item).to_string())
            .collect(),
        intent: copy.intent.iter().map(|item| (*item).to_string()).collect(),
        interruptible: true,
        intensity: None,
    }
}

pub fn core_actions() -> Vec<ActionDecl> {
    vec![
        action_decl(
            "idle",
            ActionKind::State,
            0,
            vec![],
            ActionCopy {
                title: "Idle",
                description: "Return to the resting pose. Local blink and breath may continue. 回到休息姿态；本地眨眼和呼吸仍可继续。",
                aliases: &["rest", "休息"],
                intent: &["idle", "rest"],
            },
        ),
        action_decl(
            "nod",
            ActionKind::Oneshot,
            600,
            vec!["head.pitch".into()],
            ActionCopy {
                title: "Nod",
                description: "A short nod that usually means agreement or acknowledgement. 短促点头，通常表示同意或确认。",
                aliases: &["yes", "nodding", "点头"],
                intent: &["agree", "acknowledge"],
            },
        ),
        action_decl(
            "shake",
            ActionKind::Oneshot,
            700,
            vec!["head.yaw".into()],
            ActionCopy {
                title: "Shake",
                description: "A short head shake that usually means refusal or uncertainty. 短促摇头，通常表示拒绝或不确定。",
                aliases: &["no", "headshake", "摇头"],
                intent: &["refuse", "disagree"],
            },
        ),
        action_decl(
            "wave",
            ActionKind::Oneshot,
            800,
            vec!["head.roll".into()],
            ActionCopy {
                title: "Wave",
                description: "A small greeting tilt. This core action is a head-roll stand-in when the skin has no arm wave. 小小的招呼侧倾；皮肤没有挥手时用头部侧倾代替。",
                aliases: &["hello", "greet", "招呼"],
                intent: &["greet", "hello"],
            },
        ),
        action_decl(
            "bow",
            ActionKind::Oneshot,
            900,
            vec!["head.pitch".into()],
            ActionCopy {
                title: "Bow",
                description: "A deeper downward tilt that usually means thanks or respect. 更深的低头，通常表示感谢或敬意。",
                aliases: &["thanks", "鞠躬"],
                intent: &["thank", "respect"],
            },
        ),
    ]
}

pub fn core_expressions() -> Vec<ActionDecl> {
    vocab::EXPRESSIONS
        .iter()
        .map(|id| {
            let (title, description, aliases, intent) = match *id {
                "expression.neutral" => (
                    "Neutral",
                    "Clear strong emotion and return to a calm face.",
                    &["neutral", "calm"][..],
                    &["neutral"][..],
                ),
                "expression.happy" => (
                    "Happy",
                    "Show a pleased or friendly expression.",
                    &["happy", "smile"][..],
                    &["happy", "joy"][..],
                ),
                "expression.sad" => (
                    "Sad",
                    "Show a sad or disappointed expression.",
                    &["sad"][..],
                    &["sad"][..],
                ),
                "expression.angry" => (
                    "Angry",
                    "Show an angry or stern expression.",
                    &["angry"][..],
                    &["angry"][..],
                ),
                "expression.surprised" => (
                    "Surprised",
                    "Show a surprised expression.",
                    &["surprised"][..],
                    &["surprised"][..],
                ),
                "expression.shy" => (
                    "Shy",
                    "Show a shy or reserved expression.",
                    &["shy", "relaxed"][..],
                    &["shy"][..],
                ),
                _ => (
                    "Expression",
                    "A declared facial expression.",
                    &[][..],
                    &[][..],
                ),
            };
            action_decl(
                id,
                ActionKind::State,
                0,
                vec!["mouth.form".into()],
                ActionCopy {
                    title,
                    description,
                    aliases,
                    intent,
                },
            )
        })
        .collect()
}

pub fn default_local_motion() -> Vec<String> {
    vec!["blink".into(), "breath".into()]
}
