//! VRM adapter. Maps UPAP channels onto head pose and blendshapes.
//! A future loader can feed a real `.vrm` file; v1 ships a software puppet
//! with the same native names so hosts stay backend-agnostic.

mod inspect;

use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

pub use inspect::{inspect_vrm, VrmInspect};
use upap_proto::{
    core_actions, core_expressions, default_channel, Capabilities, DegradeRule, PuppetInfo,
    SpeechDecl,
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
    pub fn default_mapping() -> Self {
        serde_json::from_str(include_str!("../mapping.default.json")).expect("default vrm mapping")
    }

    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, String> {
        let text = fs::read_to_string(path.as_ref()).map_err(|err| err.to_string())?;
        serde_json::from_str(&text).map_err(|err| err.to_string())
    }
}

pub struct VrmPuppet {
    capabilities: Capabilities,
    mapping: Mapping,
    native: BTreeMap<String, f32>,
    split_eyes: bool,
}

impl VrmPuppet {
    pub fn demo() -> Self {
        Self::new(true, Mapping::default_mapping())
    }

    pub fn linked_eyes() -> Self {
        Self::new(false, Mapping::default_mapping())
    }

    pub fn from_model_path(path: impl AsRef<Path>, mapping: Mapping) -> Result<Self, String> {
        let info = inspect_vrm(path)?;
        let mut puppet = Self::new(info.split_eyes, mapping);
        puppet.capabilities.puppet.id = info.id;
        puppet.capabilities.puppet.name = info.name;
        if !info.blendshapes.is_empty() {
            puppet.retain_available_blendshapes(&info.blendshapes);
        }
        puppet.retain_available_expressions(&info.blendshapes);
        puppet.prune_degrade_rules();
        Ok(puppet)
    }

    fn prune_degrade_rules(&mut self) {
        let channels: Vec<String> = self
            .capabilities
            .channels
            .iter()
            .map(|channel| channel.id.clone())
            .collect();
        let actions: Vec<String> = self
            .capabilities
            .actions
            .iter()
            .map(|action| action.id.clone())
            .collect();
        self.capabilities.degrade.retain(|rule| {
            channels.iter().any(|id| id == &rule.to) || actions.iter().any(|id| id == &rule.to)
        });
    }

    fn retain_available_expressions(&mut self, blendshapes: &[String]) {
        if blendshapes.is_empty() {
            return;
        }
        let mapping = self.mapping.clone();
        self.capabilities.actions.retain(|action| {
            if !action.id.starts_with("expression.") {
                return true;
            }
            mapping
                .expressions
                .get(&action.id)
                .is_some_and(|target| expression_matches(blendshapes, &action.id, &target.native))
        });
    }

    fn retain_available_blendshapes(&mut self, blendshapes: &[String]) {
        let mapping = self.mapping.clone();
        self.capabilities.channels.retain(|channel| {
            if channel.id.starts_with("head.") || channel.id.starts_with("gaze.") {
                return true;
            }
            mapping.channels.get(&channel.id).is_some_and(|target| {
                blendshapes
                    .iter()
                    .any(|name| name.eq_ignore_ascii_case(&target.native))
            }) || channel.id == "eye.open"
        });
        for viseme in upap_proto::vocab::VISEMES {
            if self.capabilities.channel(viseme).is_none()
                && self.capabilities.channel("mouth.open").is_some()
                && !self
                    .capabilities
                    .degrade
                    .iter()
                    .any(|rule| rule.from == *viseme)
            {
                self.capabilities.degrade.push(upap_proto::DegradeRule {
                    from: (*viseme).into(),
                    to: "mouth.open".into(),
                });
            }
        }
        if !self.capabilities.has_profile("viseme")
            && upap_proto::vocab::VISEMES
                .iter()
                .any(|viseme| self.capabilities.channel(viseme).is_some())
        {
            self.capabilities.puppet.profiles.push("viseme".into());
        }
        if !upap_proto::vocab::VISEMES
            .iter()
            .any(|viseme| self.capabilities.channel(viseme).is_some())
        {
            self.capabilities
                .puppet
                .profiles
                .retain(|profile| profile != "viseme");
        }
        if self.capabilities.channel("mouth.form").is_none() {
            self.capabilities
                .actions
                .retain(|action| !action.id.starts_with("expression."));
        }
    }

    pub fn new(split_eyes: bool, mapping: Mapping) -> Self {
        let mut channels = vec![
            default_channel("head.yaw"),
            default_channel("head.pitch"),
            default_channel("head.roll"),
            default_channel("gaze.x"),
            default_channel("gaze.y"),
            default_channel("mouth.open"),
            default_channel("mouth.form"),
            default_channel("mouth.aa"),
            default_channel("mouth.ih"),
            default_channel("mouth.ou"),
            default_channel("mouth.ee"),
            default_channel("mouth.oh"),
        ];
        let mut degrade = Vec::new();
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
        let capabilities = Capabilities {
            puppet: PuppetInfo {
                id: if split_eyes {
                    "demo-vrm".into()
                } else {
                    "demo-vrm-linked".into()
                },
                name: "Demo VRM".into(),
                backend: "vrm".into(),
                profiles: vec![
                    "core".into(),
                    "face".into(),
                    "speech".into(),
                    "stream".into(),
                    "viseme".into(),
                ],
            },
            actions,
            channels,
            speech: SpeechDecl {
                states: vec![
                    "idle".into(),
                    "listening".into(),
                    "thinking".into(),
                    "speaking".into(),
                ],
                mouth: vec!["amplitude".into()],
            },
            degrade,
            extensions: vec!["vendor.vrm.blendshape".into()],
        };
        Self {
            capabilities,
            mapping,
            native: BTreeMap::new(),
            split_eyes,
        }
    }
}

impl PuppetBackend for VrmPuppet {
    fn capabilities(&self) -> Capabilities {
        self.capabilities.clone()
    }

    fn apply_pose(&mut self, pose: &Pose) -> ApplyReport {
        let mut native = BTreeMap::new();
        for (channel, value) in &pose.channels {
            if channel == "eye.open" && !self.split_eyes {
                native.insert("Blink".into(), 1.0 - *value);
                continue;
            }
            if let Some(target) = self.mapping.channels.get(channel) {
                native.insert(target.native.clone(), target.bias + *value * target.scale);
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

fn expression_matches(available: &[String], action_id: &str, native: &str) -> bool {
    let short = action_id.trim_start_matches("expression.");
    available.iter().any(|name| {
        name.eq_ignore_ascii_case(native)
            || name.eq_ignore_ascii_case(action_id)
            || name.eq_ignore_ascii_case(short)
    })
}
