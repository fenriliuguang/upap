use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use upap_cubism::{resolve_core_path, CubismModel};
use upap_render::{PuppetRenderer, DEFAULT_HEIGHT, DEFAULT_WIDTH};

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn mock_core_path() -> PathBuf {
    let mut candidates = Vec::new();
    if let Ok(dir) = std::env::var("CARGO_TARGET_DIR") {
        candidates.push(PathBuf::from(dir).join("debug"));
    }
    candidates.push(workspace_root().join("target/debug"));
    let names = if cfg!(windows) {
        ["upap_cubism_mock.dll"]
    } else if cfg!(target_os = "macos") {
        ["libupap_cubism_mock.dylib"]
    } else {
        ["libupap_cubism_mock.so"]
    };
    for dir in &candidates {
        let path = dir.join(names[0]);
        if path.is_file() {
            return path;
        }
    }
    let status = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["build", "-p", "upap-cubism-mock"])
        .current_dir(workspace_root())
        .status()
        .expect("build mock core");
    assert!(status.success(), "failed to build mock Cubism Core");
    candidates
        .into_iter()
        .map(|dir| dir.join(names[0]))
        .find(|path| path.is_file())
        .expect("mock Cubism Core library")
}

fn write_png(path: &Path) {
    let mut rgba = vec![0u8; 16 * 16 * 4];
    for (index, pixel) in rgba.chunks_exact_mut(4).enumerate() {
        let y = index / 16;
        if y > 10 {
            pixel[0] = 180;
            pixel[1] = 48;
            pixel[2] = 48;
        } else {
            pixel[0] = 232;
            pixel[1] = 176;
            pixel[2] = 132;
        }
        pixel[3] = 255;
    }
    image::save_buffer(path, &rgba, 16, 16, image::ColorType::Rgba8).unwrap();
}

fn write_fixture(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
    std::fs::write(
        dir.join("demo.model3.json"),
        r#"{
          "FileReferences": {
            "Moc": "demo.moc3",
            "Textures": ["texture_00.png"],
            "DisplayInfo": "demo.cdi3.json",
            "Expressions": [{ "Name": "happy", "File": "happy.exp3.json" }]
          },
          "Groups": [{ "Name": "EyeBlink", "Ids": ["ParamEyeLOpen", "ParamEyeROpen"] }]
        }"#,
    )
    .unwrap();
    std::fs::write(dir.join("demo.moc3"), b"MOC3mock-bytes-for-upap-tests").unwrap();
    std::fs::write(
        dir.join("demo.cdi3.json"),
        r#"{ "Parameters": [{ "Id": "ParamAngleX" }, { "Id": "ParamMouthOpenY" }] }"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("happy.exp3.json"),
        r#"{ "Type": "Live2D Expression", "Parameters": [{ "Id": "ParamMouthForm", "Value": 1.0, "Blend": "Add" }] }"#,
    )
    .unwrap();
    write_png(&dir.join("texture_00.png"));
}

#[test]
fn missing_core_is_not_resolved() {
    assert!(resolve_core_path(None, None).is_none());
}

#[test]
fn mock_core_loads_model_and_deforms_mouth() {
    let dir = std::env::temp_dir().join("upap-cubism-runtime");
    write_fixture(&dir);
    let mut model = CubismModel::load(mock_core_path(), &dir).unwrap();
    assert_eq!(model.textures().len(), 1);
    assert!(model.core_version() > 0);
    let idle = model.draw_meshes().unwrap();
    let idle_mouth = idle[1].vertices[0].position[1];
    let mut speaking = BTreeMap::new();
    speaking.insert("ParamMouthOpenY".into(), 1.0);
    speaking.insert("exp_happy".into(), 1.0);
    model.apply_native(&speaking).unwrap();
    let spoken = model.draw_meshes().unwrap();
    assert!(spoken[1].vertices[0].position[1] > idle_mouth);
}

#[test]
fn cubism_renderer_changes_when_speaking() {
    let dir = std::env::temp_dir().join("upap-cubism-render");
    write_fixture(&dir);
    let mut model = CubismModel::load(mock_core_path(), &dir).unwrap();
    let mut renderer = PuppetRenderer::from_textures(model.textures().to_vec());
    let idle_meshes = {
        model.apply_native(&BTreeMap::new()).unwrap();
        model.draw_meshes().unwrap()
    };
    let idle = renderer.render_meshes(&idle_meshes, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut speaking = BTreeMap::new();
    speaking.insert("ParamMouthOpenY".into(), 1.0);
    model.apply_native(&speaking).unwrap();
    let spoken_meshes = model.draw_meshes().unwrap();
    let spoken = renderer.render_meshes(&spoken_meshes, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), spoken.checksum());
    assert!(idle
        .encode_png()
        .unwrap()
        .starts_with(&[0x89, b'P', b'N', b'G']));
}
