use serde_json::Value;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct VrmInspect {
    pub id: String,
    pub name: String,
    pub split_eyes: bool,
    pub blendshapes: Vec<String>,
}

pub fn inspect_vrm(path: impl AsRef<Path>) -> Result<VrmInspect, String> {
    let path = path.as_ref();
    let bytes = fs::read(path).map_err(|err| err.to_string())?;
    let json = if bytes.starts_with(b"glTF") {
        glb_json(&bytes)?
    } else {
        serde_json::from_slice(&bytes).map_err(|err| err.to_string())?
    };
    Ok(inspect_json(path, &json))
}

fn glb_json(bytes: &[u8]) -> Result<Value, String> {
    if bytes.len() < 20 {
        return Err("glb too small".into());
    }
    let json_len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let json_type = u32::from_le_bytes(bytes[16..20].try_into().unwrap());
    if json_type != 0x4E4F534A {
        return Err("glb first chunk is not JSON".into());
    }
    let start = 20;
    let end = start + json_len;
    if bytes.len() < end {
        return Err("glb json chunk truncated".into());
    }
    serde_json::from_slice(&bytes[start..end]).map_err(|err| err.to_string())
}

fn inspect_json(path: &Path, json: &Value) -> VrmInspect {
    let mut blendshapes = Vec::new();
    if let Some(meshes) = json.get("meshes").and_then(Value::as_array) {
        for mesh in meshes {
            if let Some(names) = mesh
                .pointer("/extras/targetNames")
                .and_then(Value::as_array)
            {
                for name in names {
                    if let Some(name) = name.as_str() {
                        blendshapes.push(name.to_string());
                    }
                }
            }
        }
    }
    collect_vrm0_groups(json, &mut blendshapes);
    collect_vrm1_expressions(json, &mut blendshapes);
    blendshapes.sort();
    blendshapes.dedup();

    let split_eyes = has_name(&blendshapes, &["Blink_L", "blinkLeft", "BlinkLeft"])
        && has_name(&blendshapes, &["Blink_R", "blinkRight", "BlinkRight"]);
    let name = json
        .pointer("/extensions/VRM/meta/title")
        .or_else(|| json.pointer("/extensions/VRMC_vrm/meta/name"))
        .and_then(Value::as_str)
        .unwrap_or("VRM Puppet")
        .to_string();
    let id = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("vrm")
        .to_string();
    VrmInspect {
        id,
        name,
        split_eyes,
        blendshapes,
    }
}

fn collect_vrm0_groups(json: &Value, out: &mut Vec<String>) {
    if let Some(groups) = json
        .pointer("/extensions/VRM/blendShapeMaster/blendShapeGroups")
        .and_then(Value::as_array)
    {
        for group in groups {
            if let Some(name) = group.get("name").and_then(Value::as_str) {
                out.push(name.to_string());
            }
            if let Some(preset) = group.get("presetName").and_then(Value::as_str) {
                out.push(preset.to_string());
            }
        }
    }
}

fn collect_vrm1_expressions(json: &Value, out: &mut Vec<String>) {
    if let Some(preset) = json
        .pointer("/extensions/VRMC_vrm/expressions/preset")
        .and_then(Value::as_object)
    {
        out.extend(preset.keys().cloned());
    }
    if let Some(custom) = json
        .pointer("/extensions/VRMC_vrm/expressions/custom")
        .and_then(Value::as_object)
    {
        out.extend(custom.keys().cloned());
    }
}

fn has_name(names: &[String], candidates: &[&str]) -> bool {
    names.iter().any(|name| {
        candidates
            .iter()
            .any(|candidate| name.eq_ignore_ascii_case(candidate))
    })
}
