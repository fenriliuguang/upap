//! CPU software renderer for UPAP native snapshots.
//!
//! Hosts stay backend-agnostic. This crate reads adapter `native_snapshot()`
//! values and draws a desktop-pet head. It does not load Cubism or a full
//! textured glTF pipeline.

mod pose;
mod raster;

pub use pose::{pose_from_native, FacePose};
pub use raster::{render_face, Frame};

pub const DEFAULT_WIDTH: u32 = 800;
pub const DEFAULT_HEIGHT: u32 = 600;
