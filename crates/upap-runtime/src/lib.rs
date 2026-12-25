//! Local UPAP runtime: timelines, blending, arbitration, degradation, and idle.

mod backend;
mod fake;
mod runtime;
mod suite;

pub use backend::{ApplyReport, Pose, PuppetBackend};
pub use fake::FakePuppet;
pub use runtime::{HandleResult, Runtime};
pub use suite::{run_core_suite, run_fake_suite, run_linked_suite};

pub use upap_proto as proto;
