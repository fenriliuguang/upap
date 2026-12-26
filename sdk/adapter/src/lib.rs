//! Adapter SDK for third-party UPAP backends.
//!
//! Hosts stay backend-agnostic. An adapter loads a mapping document, declares
//! capabilities, and maps UPAP channels onto native parameter names.

use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;
use upap_proto::{
    core_actions, core_expressions, default_channel, default_local_motion, viseme_mutex_group,
    Capabilities, DegradeRule, DeriveDecl, PuppetInfo, SpeechDecl, StreamAck,
};
use upap_runtime::{ApplyReport, Pose, PuppetBackend};

#[derive(Debug, Clone, Deserialize)]
pub struct Mapping {
    pub backend: String,
    #[serde(default)]
    pub channels: HashMap<String, NativeTarget>,
    #[serde(default)]
    pub actions: HashMap<String, NativeTarget>,
    #[serde(default)]
    pub expressions: HashMap<String, NativeTarget>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NativeTarget {
    pub native: String,
    #[serde(default = "one")]
    pub scale: f32,
    #[serde(default)]
    pub bias: f32,
}

fn one() -> f32 {
    1.0
}

impl Mapping {
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|err| err.to_string())
    }

    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, String> {
        let text = fs::read_to_string(path.as_ref()).map_err(|err| err.to_string())?;
        Self::from_json(&text)
    }

    pub fn native_value(&self, channel: &str, value: f32) -> Option<(String, f32)> {
        self.channels
            .get(channel)
            .map(|target| (target.native.clone(), target.bias + value * target.scale))
    }
}

pub fn default_speech() -> SpeechDecl {
    SpeechDecl {
        states: vec![
            "idle".into(),
            "listening".into(),
            "thinking".into(),
            "speaking".into(),
        ],
        mouth: vec!["amplitude".into()],
    }
}

pub fn prune_degrade_rules(capabilities: &mut Capabilities) {
    let channels: Vec<String> = capabilities
        .channels
        .iter()
        .map(|channel| channel.id.clone())
        .collect();
    let actions: Vec<String> = capabilities
        .actions
        .iter()
        .map(|action| action.id.clone())
        .collect();
    capabilities.degrade.retain(|rule| {
        channels.iter().any(|id| id == &rule.to) || actions.iter().any(|id| id == &rule.to)
    });
    capabilities.sync_mutex_groups();
    capabilities.sync_derive();
}

pub fn expression_matches(available: &[String], action_id: &str, native: &str) -> bool {
    let short = action_id.trim_start_matches("expression.");
    available.iter().any(|name| {
        name.eq_ignore_ascii_case(native)
            || name.eq_ignore_ascii_case(action_id)
            || name.eq_ignore_ascii_case(short)
            || name.eq_ignore_ascii_case(&format!("exp_{short}"))
    })
}

pub fn face_capabilities(
    id: &str,
    name: &str,
    backend: &str,
    split_eyes: bool,
    visemes: bool,
) -> Capabilities {
    let mut channels = vec![
        default_channel("head.yaw"),
        default_channel("head.pitch"),
        default_channel("head.roll"),
        default_channel("gaze.x"),
        default_channel("gaze.y"),
        default_channel("mouth.open"),
        default_channel("mouth.form"),
    ];
    let mut degrade = Vec::new();
    let mut profiles = vec![
        "core".into(),
        "face".into(),
        "speech".into(),
        "stream".into(),
    ];
    if visemes {
        for viseme in upap_proto::vocab::VISEMES {
            channels.push(default_channel(viseme));
        }
        profiles.push("viseme".into());
    } else {
        for viseme in upap_proto::vocab::VISEMES {
            degrade.push(DegradeRule {
                from: (*viseme).into(),
                to: "mouth.open".into(),
            });
        }
    }
    if split_eyes {
        channels.push(default_channel("eye.left.open"));
        channels.push(default_channel("eye.right.open"));
    } else {
        channels.push(default_channel("eye.open"));
        degrade.push(DegradeRule {
            from: "eye.left.open".into(),
            to: "eye.open".into(),
        });
        degrade.push(DegradeRule {
            from: "eye.right.open".into(),
            to: "eye.open".into(),
        });
    }
    let mut actions = core_actions();
    actions.extend(core_expressions());
    let mut capabilities = Capabilities {
        puppet: PuppetInfo {
            id: id.into(),
            name: name.into(),
            backend: backend.into(),
            profiles,
        },
        actions,
        channels,
        speech: default_speech(),
        degrade,
        mutex_groups: vec![],
        extensions: vec![],
        derive: DeriveDecl::default(),
        local_motion: default_local_motion(),
        stream_ack: StreamAck::None,
    };
    if let Some(group) = viseme_mutex_group(&capabilities) {
        capabilities.mutex_groups.push(group);
    }
    capabilities
}

/// Software backend that maps UPAP poses through a mapping document.
pub struct MappedPuppet {
    capabilities: Capabilities,
    mapping: Mapping,
    native: BTreeMap<String, f32>,
}

impl MappedPuppet {
    pub fn new(capabilities: Capabilities, mapping: Mapping) -> Self {
        Self {
            capabilities,
            mapping,
            native: BTreeMap::new(),
        }
    }

    pub fn mapping(&self) -> &Mapping {
        &self.mapping
    }
}

impl PuppetBackend for MappedPuppet {
    fn capabilities(&self) -> Capabilities {
        self.capabilities.clone()
    }

    fn apply_pose(&mut self, pose: &Pose) -> ApplyReport {
        let mut native = BTreeMap::new();
        for (channel, value) in &pose.channels {
            if let Some((name, mapped)) = self.mapping.native_value(channel, *value) {
                native.insert(name, mapped);
            }
        }
        if let Some(expression) = &pose.expression {
            if let Some(target) = self.mapping.expressions.get(expression) {
                native.insert(target.native.clone(), 1.0);
            }
        }
        self.native = native.clone();
        ApplyReport { native }
    }

    fn native_snapshot(&self) -> BTreeMap<String, f32> {
        self.native.clone()
    }

    fn play_native_action(&mut self, action_id: &str) {
        if let Some(target) = self.mapping.actions.get(action_id) {
            self.native.insert(target.native.clone(), 1.0);
        }
    }

    fn stop_native_action(&mut self) {
        self.native.retain(|name, _| !name.starts_with("clip."));
    }
}
