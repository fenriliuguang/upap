use crate::core::{AlignedBuf, CubismCore, ALIGN_MOC, ALIGN_MODEL};
use serde_json::Value;
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};
use upap_render::{
    DrawMesh, DrawVertex, MaterialBlend, MaterialCull, MaterialCutoff, MaterialGi,
    MaterialLightColorAttenuation, MaterialMetallicRoughness, MaterialOcclusion,
    MaterialOutlineLightingMix, MaterialReceiveShadow, MaterialRenderQueue, MaterialRimShape,
    MaterialShading, MaterialTextureTransforms, MaterialUnlit, MaterialUvAnimation, TextureImage,
};

#[derive(Debug, Clone)]
pub struct ExpressionParam {
    pub id: String,
    pub value: f32,
    pub blend: String,
}

#[derive(Debug, Clone)]
pub struct LoadedExpression {
    pub name: String,
    pub parameters: Vec<ExpressionParam>,
}

pub struct CubismModel {
    core: CubismCore,
    _moc_memory: AlignedBuf,
    _model_memory: AlignedBuf,
    moc: *mut c_void,
    model: *mut c_void,
    parameter_ids: Vec<String>,
    defaults: Vec<f32>,
    mins: Vec<f32>,
    maxs: Vec<f32>,
    expressions: Vec<LoadedExpression>,
    textures: Vec<TextureImage>,
    canvas_height_units: f32,
    name: String,
}

unsafe impl Send for CubismModel {}

impl CubismModel {
    pub fn load(core_path: impl AsRef<Path>, model_path: impl AsRef<Path>) -> Result<Self, String> {
        let model_json = resolve_model_json(model_path.as_ref())?;
        let base = model_json
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();
        let document: Value = read_json(&model_json)?;
        let moc_name = document
            .pointer("/FileReferences/Moc")
            .and_then(Value::as_str)
            .ok_or_else(|| "model3.json is missing FileReferences.Moc".to_string())?;
        let moc_bytes = fs::read(base.join(moc_name)).map_err(|err| err.to_string())?;
        if moc_bytes.len() < 4 {
            return Err("moc3 file is too small".into());
        }
        let core = CubismCore::load(core_path)?;
        let mut moc_memory = AlignedBuf::from_bytes(&moc_bytes, ALIGN_MOC);
        let moc = core.revive_moc(&mut moc_memory)?;
        let model_size = unsafe { core.sizeof_model(moc)? } as usize;
        let mut model_memory = AlignedBuf::zeroed(model_size, ALIGN_MODEL);
        let model = unsafe { core.init_model(moc, &mut model_memory)? };
        let parameter_ids = unsafe { core.parameter_ids(model)? };
        let defaults = unsafe { core.parameter_defaults(model)? };
        let (mins, maxs) = unsafe { core.parameter_range(model)? };
        let (canvas, _origin, ppu) = unsafe { core.canvas(model) };
        let textures = load_textures(&base, &document)?;
        let expressions = load_expressions(&base, &document)?;
        let name = model_json
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("live2d")
            .trim_end_matches(".model3")
            .to_string();
        let mut loaded = Self {
            core,
            _moc_memory: moc_memory,
            _model_memory: model_memory,
            moc,
            model,
            parameter_ids,
            defaults,
            mins,
            maxs,
            expressions,
            textures,
            canvas_height_units: (canvas.y / ppu).max(0.1),
            name,
        };
        loaded.reset_parameters();
        unsafe { loaded.core.update_model(loaded.model) };
        let _ = loaded.moc;
        Ok(loaded)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn textures(&self) -> &[TextureImage] {
        &self.textures
    }

    pub fn core_version(&self) -> u32 {
        self.core.version()
    }

    pub fn apply_native(&mut self, native: &BTreeMap<String, f32>) -> Result<(), String> {
        self.reset_parameters();
        {
            let ids = self.parameter_ids.clone();
            let mins = self.mins.clone();
            let maxs = self.maxs.clone();
            let values = unsafe { self.core.parameter_values_mut(self.model)? };
            for (index, id) in ids.iter().enumerate() {
                if let Some(value) = native.get(id) {
                    values[index] = value.clamp(mins[index], maxs[index]);
                }
            }
            for (name, weight) in native {
                if *weight <= 0.0 {
                    continue;
                }
                if let Some(expression) = find_expression(&self.expressions, name) {
                    apply_expression(values, &ids, &mins, &maxs, expression, *weight);
                }
            }
        }
        unsafe { self.core.update_model(self.model) };
        Ok(())
    }

    pub fn draw_meshes(&self) -> Result<Vec<DrawMesh>, String> {
        let mut drawables = unsafe { self.core.drawables(self.model)? };
        drawables.sort_by_key(|item| item.render_order);
        let scale = 1.55 / self.canvas_height_units;
        let mut meshes = Vec::new();
        for (order, drawable) in drawables.into_iter().enumerate() {
            if !drawable.visible || drawable.opacity <= 0.01 || drawable.indices.len() < 3 {
                continue;
            }
            let z = order as f32 * 0.01;
            let mut vertices = Vec::with_capacity(drawable.positions.len());
            for (position, uv) in drawable.positions.iter().zip(drawable.uvs.iter()) {
                vertices.push(DrawVertex {
                    position: [position.x * scale, position.y * scale, z],
                    normal: [0.0, 0.0, 1.0],
                    tangent: [1.0, 0.0, 0.0, 1.0],
                    uv: [uv.x, 1.0 - uv.y],
                    uv1: [uv.x, 1.0 - uv.y],
                    uv2: [uv.x, 1.0 - uv.y],
                    uv3: [uv.x, 1.0 - uv.y],
                    uv4: [uv.x, 1.0 - uv.y],
                    uv5: [uv.x, 1.0 - uv.y],
                    uv6: [uv.x, 1.0 - uv.y],
                    uv7: [uv.x, 1.0 - uv.y],
                    uv8: [uv.x, 1.0 - uv.y],
                    uv9: [uv.x, 1.0 - uv.y],
                    uv10: [uv.x, 1.0 - uv.y],
                    uv11: [uv.x, 1.0 - uv.y],
                    uv12: [uv.x, 1.0 - uv.y],
                    uv13: [uv.x, 1.0 - uv.y],
                    uv14: [uv.x, 1.0 - uv.y],
                    uv15: [uv.x, 1.0 - uv.y],
                    color: [1.0, 1.0, 1.0, drawable.opacity.clamp(0.0, 1.0)],
                    emission: [0.0, 0.0, 0.0],
                    shade: [1.0, 1.0, 1.0],
                    rim: [0.0, 0.0, 0.0],
                    matcap: [0.0, 0.0, 0.0],
                    outline: [0.0, 0.0, 0.0],
                    outline_width: 0.0,
                });
            }
            meshes.push(DrawMesh {
                vertices,
                indices: drawable
                    .indices
                    .iter()
                    .map(|index| u32::from(*index))
                    .collect(),
                texture: usize::try_from(drawable.texture).ok(),
                shade_texture: None,
                rim_texture: None,
                matcap_texture: None,
                emission_texture: None,
                uv_animation: MaterialUvAnimation::default(),
                shading: MaterialShading::default(),
                rim_shape: MaterialRimShape::default(),
                outline_lighting_mix: MaterialOutlineLightingMix::default(),
                gi: MaterialGi::default(),
                receive_shadow: MaterialReceiveShadow::default(),
                light_color_attenuation: MaterialLightColorAttenuation::default(),
                normal_texture: None,
                normal_scale: 1.0,
                cull: MaterialCull::default(),
                unlit: MaterialUnlit::default(),
                occlusion: MaterialOcclusion::default(),
                metallic_roughness: MaterialMetallicRoughness::default(),
                cutoff: MaterialCutoff::default(),
                blend: MaterialBlend::default(),
                render_queue: MaterialRenderQueue::default(),
                texture_transforms: MaterialTextureTransforms::default(),
            });
        }
        if meshes.is_empty() {
            return Err("Cubism model produced no visible drawables".into());
        }
        Ok(meshes)
    }

    fn reset_parameters(&mut self) {
        if let Ok(values) = unsafe { self.core.parameter_values_mut(self.model) } {
            for (slot, default) in values.iter_mut().zip(self.defaults.iter()) {
                *slot = *default;
            }
        }
    }
}

fn find_expression<'a>(
    expressions: &'a [LoadedExpression],
    native: &str,
) -> Option<&'a LoadedExpression> {
    let short = native
        .strip_prefix("exp_")
        .or_else(|| native.strip_prefix("expression."))
        .unwrap_or(native);
    expressions.iter().find(|item| {
        item.name.eq_ignore_ascii_case(native)
            || item.name.eq_ignore_ascii_case(short)
            || item.name.eq_ignore_ascii_case(&format!("exp_{short}"))
    })
}

fn apply_expression(
    values: &mut [f32],
    ids: &[String],
    mins: &[f32],
    maxs: &[f32],
    expression: &LoadedExpression,
    weight: f32,
) {
    for parameter in &expression.parameters {
        let Some(index) = ids.iter().position(|id| id == &parameter.id) else {
            continue;
        };
        let current = values[index];
        let next = match parameter.blend.to_ascii_lowercase().as_str() {
            "multiply" => current * (1.0 + (parameter.value - 1.0) * weight),
            "overwrite" => current + (parameter.value - current) * weight,
            _ => current + parameter.value * weight,
        };
        values[index] = next.clamp(mins[index], maxs[index]);
    }
}

fn resolve_model_json(path: &Path) -> Result<PathBuf, String> {
    if path.is_file() {
        return Ok(path.to_path_buf());
    }
    if path.is_dir() {
        let entries = fs::read_dir(path).map_err(|err| err.to_string())?;
        for entry in entries {
            let entry = entry.map_err(|err| err.to_string())?;
            let name = entry.file_name();
            if name.to_string_lossy().ends_with(".model3.json") {
                return Ok(entry.path());
            }
        }
        return Err("directory does not contain a .model3.json file".into());
    }
    Err(format!("live2d path not found: {}", path.display()))
}

fn load_textures(base: &Path, document: &Value) -> Result<Vec<TextureImage>, String> {
    let Some(items) = document
        .pointer("/FileReferences/Textures")
        .and_then(Value::as_array)
    else {
        return Ok(Vec::new());
    };
    let mut textures = Vec::new();
    for item in items {
        let Some(name) = item.as_str() else {
            continue;
        };
        let image = image::open(base.join(name)).map_err(|err| err.to_string())?;
        let rgba = image.to_rgba8();
        textures.push(TextureImage {
            width: rgba.width(),
            height: rgba.height(),
            rgba: rgba.into_raw(),
            sampler: Default::default(),
        });
    }
    Ok(textures)
}

fn load_expressions(base: &Path, document: &Value) -> Result<Vec<LoadedExpression>, String> {
    let Some(items) = document
        .pointer("/FileReferences/Expressions")
        .and_then(Value::as_array)
    else {
        return Ok(Vec::new());
    };
    let mut expressions = Vec::new();
    for item in items {
        let Some(name) = item.get("Name").and_then(Value::as_str) else {
            continue;
        };
        let Some(file) = item.get("File").and_then(Value::as_str) else {
            continue;
        };
        let document = read_json(&base.join(file))?;
        let mut parameters = Vec::new();
        if let Some(list) = document.get("Parameters").and_then(Value::as_array) {
            for parameter in list {
                let Some(id) = parameter.get("Id").and_then(Value::as_str) else {
                    continue;
                };
                parameters.push(ExpressionParam {
                    id: id.to_string(),
                    value: parameter
                        .get("Value")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0) as f32,
                    blend: parameter
                        .get("Blend")
                        .and_then(Value::as_str)
                        .unwrap_or("Add")
                        .to_string(),
                });
            }
        }
        expressions.push(LoadedExpression {
            name: name.to_string(),
            parameters,
        });
    }
    Ok(expressions)
}

fn read_json(path: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|err| err.to_string())?;
    serde_json::from_str(&text).map_err(|err| err.to_string())
}
