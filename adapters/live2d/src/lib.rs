//! Live2D adapter.
//!
//! Cubism SDK is not bundled: it is not open source and has its own license.
//! This crate implements the Live2D control surface (parameters and expressions)
//! so a Cubism or VTube Studio binding can consume `native_snapshot()`.

mod inspect;

use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;
use upap_proto::{
    core_actions, core_expressions, default_channel, Capabilities, DegradeRule, PuppetInfo,
    SpeechDecl,
};
use upap_runtime::{ApplyReport, Pose, PuppetBackend};

pub use inspect::{inspect_live2d, Live2dInspect};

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
}

fn one() -> f32 {
    1.0
}

impl Mapping {
    pub fn default_mapping() -> Self {
        serde_json::from_str(include_str!("../mapping.default.json"))
            .expect("default live2d mapping")
    }

    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, String> {
        let text = fs::read_to_string(path.as_ref()).map_err(|err| err.to_string())?;
        serde_json::from_str(&text).map_err(|err| err.to_string())
    }
}

pub struct Live2dPuppet {
    capabilities: Capabilities,
    mapping: Mapping,
    native: BTreeMap<String, f32>,
    split_eyes: bool,
}

impl Live2dPuppet {
    pub fn demo() -> Self {
        Self::new(true, Mapping::default_mapping())
    }

    pub fn linked_eyes() -> Self {
        Self::new(false, Mapping::default_mapping())
    }

    pub fn from_model_path(path: impl AsRef<Path>, mapping: Mapping) -> Result<Self, String> {
        let info = inspect_live2d(path)?;
        let mut puppet = Self::new(info.split_eyes, mapping);
        puppet.capabilities.puppet.id = info.id;
        puppet.capabilities.puppet.name = info.name;
        if info.complete_parameters {
            puppet.retain_available_channels(&info.parameters);
        }
        puppet.retain_available_expressions(&info.expressions);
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

    fn retain_available_expressions(&mut self, expressions: &[String]) {
        if expressions.is_empty() {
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
                .is_some_and(|target| expression_matches(expressions, &action.id, &target.native))
        });
    }

    fn retain_available_channels(&mut self, parameters: &[String]) {
        let mapping = self.mapping.clone();
        self.capabilities.channels.retain(|channel| {
            mapping.channels.get(&channel.id).is_some_and(|target| {
                parameters
                    .iter()
                    .any(|name| name.eq_ignore_ascii_case(&target.native))
            }) || channel.id == "eye.open"
        });
        if self.capabilities.channel("eye.left.open").is_none()
            && self.capabilities.channel("eye.right.open").is_none()
            && self.capabilities.channel("eye.open").is_none()
            && parameters.iter().any(|name| {
                name.eq_ignore_ascii_case("ParamEyeLOpen")
                    || name.eq_ignore_ascii_case("ParamEyeROpen")
            })
        {
            self.capabilities
                .channels
                .push(upap_proto::default_channel("eye.open"));
            self.split_eyes = false;
        }
        if self.capabilities.channel("eye.left.open").is_none()
            && self.capabilities.channel("eye.open").is_some()
            && !self
                .capabilities
                .degrade
                .iter()
                .any(|rule| rule.from == "eye.left.open")
        {
            self.capabilities.degrade.push(upap_proto::DegradeRule {
                from: "eye.left.open".into(),
                to: "eye.open".into(),
            });
            self.capabilities.degrade.push(upap_proto::DegradeRule {
                from: "eye.right.open".into(),
                to: "eye.open".into(),
            });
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
        for viseme in upap_proto::vocab::VISEMES {
            degrade.push(DegradeRule {
                from: (*viseme).into(),
                to: "mouth.open".into(),
            });
        }
        let mut actions = core_actions();
        actions.extend(core_expressions());
        let capabilities = Capabilities {
            puppet: PuppetInfo {
                id: if split_eyes {
                    "demo-live2d".into()
                } else {
                    "demo-live2d-linked".into()
                },
                name: "Demo Live2D".into(),
                backend: "live2d".into(),
                profiles: vec![
                    "core".into(),
                    "face".into(),
                    "speech".into(),
                    "stream".into(),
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
            extensions: vec!["vendor.live2d.parameter".into()],
        };
        Self {
            capabilities,
            mapping,
            native: BTreeMap::new(),
            split_eyes,
        }
    }
}

impl PuppetBackend for Live2dPuppet {
    fn capabilities(&self) -> Capabilities {
        self.capabilities.clone()
    }

    fn apply_pose(&mut self, pose: &Pose) -> ApplyReport {
        let mut native = BTreeMap::new();
        for (channel, value) in &pose.channels {
            if channel == "eye.open" && !self.split_eyes {
                native.insert("ParamEyeLOpen".into(), *value);
                native.insert("ParamEyeROpen".into(), *value);
                continue;
            }
            if let Some(target) = self.mapping.channels.get(channel) {
                native.insert(target.native.clone(), *value * target.scale);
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
            || name.eq_ignore_ascii_case(&format!("exp_{short}"))
    })
}
