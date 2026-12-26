//! Optional Cubism Core runtime for UPAP.
//!
//! Cubism Core is proprietary and is not bundled. Point this crate at a
//! user-supplied Core library, then load a `.model3.json` asset, apply the
//! adapter native snapshot, and read textured drawables.

mod core;
mod model;

pub use core::{default_core_names, resolve_core_path, CubismCore};
pub use model::CubismModel;
