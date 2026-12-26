use crate::backend::{ApplyReport, Pose, PuppetBackend};
use std::collections::BTreeMap;
use upap_proto::{
    core_actions, core_expressions, default_channel, default_local_motion, viseme_mutex_group,
    Capabilities, DegradeRule, DeriveDecl, PuppetInfo, SpeechDecl, StreamAck,
};

pub struct FakePuppet {
    capabilities: Capabilities,
    native: BTreeMap<String, f32>,
}

impl FakePuppet {
    pub fn capabilities(&self) -> Capabilities {
        self.capabilities.clone()
    }

    pub fn capabilities_mut(&mut self) -> &mut Capabilities {
        &mut self.capabilities
    }

    pub fn without_stream() -> Self {
        let mut puppet = Self::full();
        puppet
            .capabilities
            .puppet
            .profiles
            .retain(|item| item != "stream");
        puppet
    }

    pub fn full() -> Self {
        Self::with_eyes(true)
    }

    pub fn linked_eyes() -> Self {
        Self::with_eyes(false)
    }

    fn with_eyes(split_eyes: bool) -> Self {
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
                    "fake-full".into()
                } else {
                    "fake-linked-eyes".into()
                },
                name: "Fake Puppet".into(),
                backend: "fake".into(),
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
            extensions: vec![],
            derive: DeriveDecl::default(),
            local_motion: default_local_motion(),
            stream_ack: StreamAck::None,
        };
        if let Some(group) = viseme_mutex_group(&capabilities) {
            capabilities.mutex_groups.push(group);
        }
        let mut native = BTreeMap::new();
        for channel in &capabilities.channels {
            native.insert(channel.id.clone(), channel.default);
        }
        Self {
            capabilities,
            native,
        }
    }
}

impl PuppetBackend for FakePuppet {
    fn capabilities(&self) -> Capabilities {
        self.capabilities.clone()
    }

    fn apply_pose(&mut self, pose: &Pose) -> ApplyReport {
        self.native = pose.channels.clone();
        ApplyReport {
            native: self.native.clone(),
        }
    }

    fn native_snapshot(&self) -> BTreeMap<String, f32> {
        self.native.clone()
    }
}
