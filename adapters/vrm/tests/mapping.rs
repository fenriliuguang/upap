use serde_json::json;
use std::collections::BTreeMap;
use upap_adapter_vrm::{inspect_vrm, Mapping, VrmPuppet};
use upap_proto::{Envelope, Source};
use upap_runtime::{Pose, PuppetBackend, Runtime};

#[test]
fn inspects_vrm_json_and_detects_split_eyes() {
    let path = std::env::temp_dir().join("upap-demo.vrm.json");
    std::fs::write(
        &path,
        r#"{
          "extensions": {
            "VRM": {
              "meta": { "title": "Inspected VRM" },
              "blendShapeMaster": {
                "blendShapeGroups": [
                  { "name": "Blink_L" },
                  { "name": "Blink_R" },
                  { "name": "A" }
                ]
              }
            }
          }
        }"#,
    )
    .unwrap();
    let info = inspect_vrm(&path).unwrap();
    assert_eq!(info.name, "Inspected VRM");
    assert!(info.split_eyes);
    let puppet = VrmPuppet::from_model_path(&path, upap_adapter_vrm::default_mapping()).unwrap();
    assert!(puppet.capabilities().channel("eye.left.open").is_some());
    assert!(puppet.capabilities().channel("mouth.aa").is_some());
    assert!(puppet.capabilities().action("expression.happy").is_none());
}

#[test]
fn loads_default_mapping_file() {
    let mapping = Mapping::from_path("mapping.default.json").expect("mapping file");
    assert_eq!(mapping.channels["mouth.open"].native, "A");
}

#[test]
fn maps_open_eye_to_blink_blendshape() {
    let mut puppet = VrmPuppet::demo();
    let mut channels = BTreeMap::new();
    channels.insert("eye.left.open".into(), 0.0);
    puppet.apply_pose(&Pose {
        channels,
        expression: None,
        action: None,
    });
    assert!((puppet.native_snapshot()["Blink_L"] - 1.0).abs() < 0.001);
}

#[test]
fn vrm_matches_core_suite() {
    upap_runtime::run_core_suite(|| Box::new(VrmPuppet::demo()));
    upap_runtime::run_linked_suite(|| Box::new(VrmPuppet::linked_eyes()));
}

#[test]
fn inspect_omits_missing_mouth_form() {
    let path = std::env::temp_dir().join("upap-vrm-partial.json");
    std::fs::write(
        &path,
        r#"{
          "extensions": {
            "VRM": {
              "meta": { "title": "Partial VRM" },
              "blendShapeMaster": {
                "blendShapeGroups": [
                  { "name": "Blink_L" },
                  { "name": "Blink_R" },
                  { "name": "A" },
                  { "name": "LookX" },
                  { "name": "LookY" }
                ]
              }
            }
          }
        }"#,
    )
    .unwrap();
    let puppet = VrmPuppet::from_model_path(&path, upap_adapter_vrm::default_mapping()).unwrap();
    assert!(puppet.capabilities().channel("mouth.open").is_some());
    assert!(puppet.capabilities().channel("mouth.form").is_none());
    assert!(puppet.capabilities().channel("mouth.aa").is_some());
    assert!(puppet.capabilities().channel("mouth.ou").is_none());
    assert!(puppet
        .capabilities()
        .degrade
        .iter()
        .any(|rule| rule.from == "mouth.ou" && rule.to == "mouth.open"));
}

#[test]
fn inspects_vrm1_expressions_and_keeps_aliased_channels() {
    let path = std::env::temp_dir().join("upap-demo-vrm1.vrm.json");
    std::fs::write(
        &path,
        r#"{
          "extensions": {
            "VRMC_vrm": {
              "meta": { "name": "Inspected VRM1" },
              "expressions": {
                "preset": {
                  "aa": {},
                  "ih": {},
                  "blinkLeft": {},
                  "blinkRight": {},
                  "happy": {}
                }
              }
            }
          }
        }"#,
    )
    .unwrap();
    let info = inspect_vrm(&path).unwrap();
    assert_eq!(info.name, "Inspected VRM1");
    assert!(info.split_eyes);
    let mut puppet =
        VrmPuppet::from_model_path(&path, upap_adapter_vrm::default_mapping()).unwrap();
    assert!(puppet.capabilities().channel("eye.left.open").is_some());
    assert!(puppet.capabilities().channel("mouth.aa").is_some());
    assert!(puppet.capabilities().channel("mouth.open").is_some());
    assert!(puppet.capabilities().action("expression.happy").is_some());
    let mut channels = BTreeMap::new();
    channels.insert("mouth.open".into(), 1.0);
    channels.insert("eye.left.open".into(), 0.0);
    puppet.apply_pose(&Pose {
        channels,
        expression: Some("expression.happy".into()),
        action: None,
    });
    let native = puppet.native_snapshot();
    assert!((native["aa"] - 1.0).abs() < 0.001);
    assert!((native["blinkLeft"] - 1.0).abs() < 0.001);
    assert!((native["happy"] - 1.0).abs() < 0.001);
}

#[test]
fn host_can_wink_without_native_names() {
    let mut runtime = Runtime::new(Box::new(VrmPuppet::demo()));
    runtime.handle(Envelope::new(
        "h",
        "hello",
        json!({"role":"controller","protocol":"upap","version":"1.0","source": Source::Ai}),
    ));
    runtime.handle(Envelope::new(
        "t",
        "track.submit",
        json!({
            "trackId": "wink",
            "keys": [
                {"tMs": 0, "channel": "eye.left.open", "value": 1.0},
                {"tMs": 100, "channel": "eye.left.open", "value": 0.0}
            ]
        }),
    ));
    runtime.tick(90);
    assert!(runtime.native_snapshot()["Blink_L"] > 0.8);
}
