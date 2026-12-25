use std::collections::BTreeMap;
use upap_proto::Capabilities;

#[derive(Debug, Clone, Default)]
pub struct Pose {
    pub channels: BTreeMap<String, f32>,
    pub expression: Option<String>,
    pub action: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ApplyReport {
    pub native: BTreeMap<String, f32>,
}

pub trait PuppetBackend: Send {
    fn capabilities(&self) -> Capabilities;
    fn apply_pose(&mut self, pose: &Pose) -> ApplyReport;
    fn native_snapshot(&self) -> BTreeMap<String, f32>;
    fn play_native_action(&mut self, _action_id: &str) {}
    fn stop_native_action(&mut self) {}
}
