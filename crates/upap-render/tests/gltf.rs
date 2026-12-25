use std::collections::BTreeMap;
use upap_render::{
    load_model, write_demo_textured_vrm, PuppetRenderer, RenderKind, DEFAULT_HEIGHT, DEFAULT_WIDTH,
};

fn fixture_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-{name}.vrm"));
    write_demo_textured_vrm(&path).unwrap();
    path
}

#[test]
fn loads_textured_vrm_meshes_and_blendshapes() {
    let path = fixture_path("load");
    let model = load_model(&path).unwrap();
    assert_eq!(model.primitives.len(), 1);
    assert_eq!(model.textures.len(), 1);
    assert_eq!(model.primitives[0].morphs.len(), 2);
    assert_eq!(model.primitives[0].morphs[0].name, "A");
    assert!(model
        .groups
        .iter()
        .any(|group| group.names.iter().any(|name| name == "A")));
}

#[test]
fn textured_renderer_changes_with_mouth_and_blink() {
    let path = fixture_path("draw");
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    assert!(matches!(
        renderer.kind(),
        RenderKind::Wgpu | RenderKind::CpuMesh
    ));
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut speaking = BTreeMap::new();
    speaking.insert("A".into(), 1.0);
    speaking.insert("Head.yaw".into(), 12.0);
    let spoken = renderer.render("vrm", &speaking, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut wink = BTreeMap::new();
    wink.insert("Blink_L".into(), 1.0);
    let winked = renderer.render("vrm", &wink, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), spoken.checksum());
    assert_ne!(idle.checksum(), winked.checksum());
    assert!(idle.pixels.iter().any(|pixel| {
        let r = (pixel >> 16) & 0xff;
        let g = (pixel >> 8) & 0xff;
        r > 140 && g > 80 && g < 220
    }));
}

#[test]
fn wgpu_backend_is_preferred_when_an_adapter_exists() {
    let path = fixture_path("wgpu");
    let renderer = PuppetRenderer::from_model_path(&path).unwrap();
    eprintln!("textured renderer backend={}", renderer.kind().as_str());
    assert_eq!(renderer.kind(), RenderKind::Wgpu);
    let mut renderer = renderer;
    let frame = renderer.render("vrm", &BTreeMap::new(), 160, 120);
    assert_eq!(frame.pixels.len(), 160 * 120);
}
