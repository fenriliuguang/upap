//! Local UPAP runtime: timelines, blending, arbitration, degradation, and idle.

mod backend;
mod fake;
mod runtime;

pub use backend::{ApplyReport, Pose, PuppetBackend};
pub use fake::FakePuppet;
pub use runtime::{HandleResult, Runtime};

pub use upap_proto as proto;
