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

    pub fn resolve_action(&self, id: &str) -> Result<(String, Option<DegradeRule>), ProtocolError> {
        if self.action(id).is_some() {
            return Ok((id.to_string(), None));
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelDecl {
    pub id: String,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub unit: String,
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeechSet {
    pub state: String,
    #[serde(default)]
    pub mouth_open: Option<f32>,
    #[serde(default)]
    pub mouth_form: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StateSnapshot {
    pub speech: String,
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

pub fn default_channel(id: &str) -> ChannelDecl {
    match id {
        "head.yaw" | "head.pitch" | "head.roll" => ChannelDecl {
            id: id.to_string(),
            min: -30.0,
            max: 30.0,
            default: 0.0,
            unit: "deg".into(),
        },
        "gaze.x" | "gaze.y" | "mouth.form" => ChannelDecl {
            id: id.to_string(),
            min: -1.0,
            max: 1.0,
            default: 0.0,
            unit: "norm".into(),
        },
        "mouth.open" => ChannelDecl {
            id: id.to_string(),
            min: 0.0,
            max: 1.0,
            default: 0.0,
            unit: "norm".into(),
        },
        id if vocab::VISEMES.contains(&id) => ChannelDecl {
            id: id.to_string(),
            min: 0.0,
            max: 1.0,
            default: 0.0,
            unit: "norm".into(),
        },
        _ => ChannelDecl {
            id: id.to_string(),
            min: 0.0,
            max: 1.0,
            default: if id.contains("open") { 1.0 } else { 0.0 },
            unit: "norm".into(),
        },
    }
}

pub fn core_actions() -> Vec<ActionDecl> {
    vec![
        ActionDecl {
            id: "idle".into(),
            kind: ActionKind::State,
            duration_ms: 0,
            channels: vec![],
        },
        ActionDecl {
            id: "nod".into(),
            kind: ActionKind::Oneshot,
            duration_ms: 600,
            channels: vec!["head.pitch".into()],
        },
        ActionDecl {
            id: "shake".into(),
            kind: ActionKind::Oneshot,
            duration_ms: 700,
            channels: vec!["head.yaw".into()],
        },
        ActionDecl {
            id: "wave".into(),
            kind: ActionKind::Oneshot,
            duration_ms: 800,
            channels: vec!["head.roll".into()],
        },
        ActionDecl {
            id: "bow".into(),
            kind: ActionKind::Oneshot,
            duration_ms: 900,
            channels: vec!["head.pitch".into()],
        },
    ]
}

pub fn core_expressions() -> Vec<ActionDecl> {
    vocab::EXPRESSIONS
        .iter()
        .map(|id| ActionDecl {
            id: (*id).to_string(),
            kind: ActionKind::State,
            duration_ms: 0,
            channels: vec!["mouth.form".into()],
        })
        .collect()
}
