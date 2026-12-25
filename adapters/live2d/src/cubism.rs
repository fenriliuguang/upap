//! Cubism binding surface.
//!
//! Cubism SDK is not bundled. A licensed runtime implements [`CubismSink`] and
//! consumes the adapter native snapshot. This module also writes a JSON
//! sidecar that an external Cubism process can poll.

use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

pub trait CubismSink {
    fn set_parameter(&mut self, id: &str, value: f32);
    fn set_expression(&mut self, id: &str, weight: f32);
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct CubismSnapshot {
    pub backend: String,
    pub parameters: BTreeMap<String, f32>,
    pub expressions: BTreeMap<String, f32>,
}

impl CubismSnapshot {
    pub fn from_native(native: &BTreeMap<String, f32>) -> Self {
        let mut snapshot = Self {
            backend: "live2d".into(),
            parameters: BTreeMap::new(),
            expressions: BTreeMap::new(),
        };
        apply_native_to_cubism(native, &mut snapshot);
        snapshot
    }

    pub fn write_path(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let json = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        fs::write(path, json)
    }
}

impl CubismSink for CubismSnapshot {
    fn set_parameter(&mut self, id: &str, value: f32) {
        self.parameters.insert(id.to_string(), value);
    }

    fn set_expression(&mut self, id: &str, weight: f32) {
        self.expressions.insert(id.to_string(), weight);
    }
}

pub fn apply_native_to_cubism(native: &BTreeMap<String, f32>, sink: &mut dyn CubismSink) {
    for (name, value) in native {
        if name.starts_with("Param") {
            sink.set_parameter(name, *value);
        } else if name.starts_with("exp_") {
            sink.set_expression(name, *value);
        }
    }
}
