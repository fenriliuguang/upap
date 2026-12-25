use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Live2dInspect {
    pub id: String,
    pub name: String,
    pub split_eyes: bool,
    pub complete_parameters: bool,
    pub parameters: Vec<String>,
    pub expressions: Vec<String>,
}

pub fn inspect_live2d(path: impl AsRef<Path>) -> Result<Live2dInspect, String> {
    let path = path.as_ref();
    let model_path = resolve_model_path(path)?;
    let model: Value = read_json(&model_path)?;
    let base = model_path.parent().unwrap_or_else(|| Path::new("."));

    let mut parameters = Vec::new();
    let mut expressions = Vec::new();
    let mut complete_parameters = false;

    if let Some(groups) = model.get("Groups").and_then(Value::as_array) {
        for group in groups {
            if group.get("Name").and_then(Value::as_str) == Some("EyeBlink") {
                if let Some(ids) = group.get("Ids").and_then(Value::as_array) {
                    for id in ids {
                        if let Some(id) = id.as_str() {
                            parameters.push(id.to_string());
                        }
                    }
                }
            }
        }
    }

    if let Some(items) = model
        .pointer("/FileReferences/Expressions")
        .and_then(Value::as_array)
    {
        for item in items {
            if let Some(name) = item.get("Name").and_then(Value::as_str) {
                expressions.push(name.to_string());
            }
        }
    }

    if let Some(display_info) = model
        .pointer("/FileReferences/DisplayInfo")
        .and_then(Value::as_str)
    {
        let cdi = read_json(&base.join(display_info))?;
        if let Some(params) = cdi.get("Parameters").and_then(Value::as_array) {
            complete_parameters = true;
            for param in params {
                if let Some(id) = param.get("Id").and_then(Value::as_str) {
                    parameters.push(id.to_string());
                }
            }
        }
    }

    parameters.sort();
    parameters.dedup();
    expressions.sort();
    expressions.dedup();

    let split_eyes =
        has_name(&parameters, "ParamEyeLOpen") && has_name(&parameters, "ParamEyeROpen");
    let name = model
        .pointer("/FileReferences/Moc")
        .and_then(Value::as_str)
        .map(|moc| moc.trim_end_matches(".moc3").to_string())
        .unwrap_or_else(|| "Live2D Puppet".into());
    let id = model_path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("live2d")
        .trim_end_matches(".model3")
        .to_string();

    Ok(Live2dInspect {
        id,
        name,
        split_eyes,
        complete_parameters,
        parameters,
        expressions,
    })
}

fn resolve_model_path(path: &Path) -> Result<PathBuf, String> {
    if path.is_file() {
        return Ok(path.to_path_buf());
    }
    if path.is_dir() {
        let entries = fs::read_dir(path).map_err(|err| err.to_string())?;
        for entry in entries {
            let entry = entry.map_err(|err| err.to_string())?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.ends_with(".model3.json") {
                return Ok(entry.path());
            }
        }
        return Err("directory does not contain a .model3.json file".into());
    }
    Err(format!("live2d path not found: {}", path.display()))
}

fn read_json(path: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|err| err.to_string())?;
    serde_json::from_str(&text).map_err(|err| err.to_string())
}

fn has_name(names: &[String], candidate: &str) -> bool {
    names
        .iter()
        .any(|name| name.eq_ignore_ascii_case(candidate))
}
