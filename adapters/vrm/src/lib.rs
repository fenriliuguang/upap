//! VRM adapter. Maps UPAP channels onto head pose, blendshapes, look-at, and expressions.
//! `--vrm` inspects a real `.vrm` / GLB file for capabilities. The renderer
//! loads the same file for textured mesh playback.

mod inspect;
mod names;

use std::collections::BTreeMap;
use std::path::Path;
use upap_adapter_sdk::{expression_matches, prune_degrade_rules};

pub use inspect::{inspect_vrm, VrmInspect};
pub use upap_adapter_sdk::{Mapping, NativeTarget};
use upap_proto::{
    core_actions, core_expressions, default_channel, default_local_motion, viseme_mutex_group,
    Capabilities, DegradeRule, DeriveDecl, PuppetInfo, SpeechDecl, StreamAck,
};
use upap_runtime::{ApplyReport, Pose, PuppetBackend};

pub fn default_mapping() -> Mapping {
    Mapping::from_json(include_str!("../mapping.default.json")).expect("default vrm mapping")
}

pub struct VrmPuppet {
    capabilities: Capabilities,
    mapping: Mapping,
    native: BTreeMap<String, f32>,
    split_eyes: bool,
    available: Vec<String>,
}

impl VrmPuppet {
    pub fn demo() -> Self {
        Self::new(true, default_mapping())
    }

    pub fn linked_eyes() -> Self {
        Self::new(false, default_mapping())
    }

    pub fn from_model_path(path: impl AsRef<Path>, mapping: Mapping) -> Result<Self, String> {
        let info = inspect_vrm(path)?;
        let mut puppet = Self::new(info.split_eyes, mapping);
        puppet.capabilities.puppet.id = info.id;
        puppet.capabilities.puppet.name = info.name;
        puppet.available = info.blendshapes.clone();
        if !info.blendshapes.is_empty() {
            puppet.retain_available_blendshapes(&info.blendshapes);
        }
        puppet.retain_available_expressions(&info.blendshapes);
        prune_degrade_rules(&mut puppet.capabilities);
        Ok(puppet)
    }

    fn resolve_native(&self, mapped: &str) -> String {
        names::available_name(&self.available, mapped)
            .unwrap_or(mapped)
            .to_string()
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
            mapping.expressions.get(&action.id).is_some_and(|target| {
                expression_matches(blendshapes, &action.id, &target.native)
                    || names::available_name(blendshapes, &target.native).is_some()
            })
        });
    }

    fn retain_available_blendshapes(&mut self, blendshapes: &[String]) {
        let mapping = self.mapping.clone();
        self.capabilities.channels.retain(|channel| {
            if channel.id.starts_with("head.") || channel.id.starts_with("gaze.") {
                return true;
            }
            mapping
                .channels
                .get(&channel.id)
                .is_some_and(|target| names::available_name(blendshapes, &target.native).is_some())
                || channel.id == "eye.open"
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
        let mut capabilities = Capabilities {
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
            mutex_groups: vec![],
            extensions: vec!["vendor.vrm.blendshape".into()],
            derive: DeriveDecl::default(),
            local_motion: default_local_motion(),
            stream_ack: StreamAck::None,
        };
        if let Some(group) = viseme_mutex_group(&capabilities) {
            capabilities.mutex_groups.push(group);
        }
        Self {
            capabilities,
            mapping,
            native: BTreeMap::new(),
            split_eyes,
            available: Vec::new(),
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
                native.insert(self.resolve_native("Blink"), 1.0 - *value);
                continue;
            }
            if let Some(target) = self.mapping.channels.get(channel) {
                native.insert(
                    self.resolve_native(&target.native),
                    target.bias + *value * target.scale,
                );
            }
        }
        if let Some(expression) = &pose.expression {
            if let Some(target) = self.mapping.expressions.get(expression) {
                native.insert(self.resolve_native(&target.native), 1.0);
            }
        }
        apply_look(&self.available, &mut native);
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

fn apply_look(available: &[String], native: &mut BTreeMap<String, f32>) {
    let gaze_x = native.get("LookX").copied().unwrap_or(0.0).clamp(-1.0, 1.0);
    let gaze_y = native.get("LookY").copied().unwrap_or(0.0).clamp(-1.0, 1.0);
    insert_look(available, native, "LookLeft", (-gaze_x).max(0.0));
    insert_look(available, native, "LookRight", gaze_x.max(0.0));
    insert_look(available, native, "LookUp", (-gaze_y).max(0.0));
    insert_look(available, native, "LookDown", gaze_y.max(0.0));
}

fn insert_look(
    available: &[String],
    native: &mut BTreeMap<String, f32>,
    mapped: &str,
    weight: f32,
) {
    let name = names::available_name(available, mapped).unwrap_or(mapped);
    native.insert(name.to_string(), weight);
}
