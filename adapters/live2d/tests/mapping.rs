use serde_json::json;
use std::collections::BTreeMap;
use upap_adapter_live2d::{inspect_live2d, Live2dPuppet, Mapping};
use upap_proto::{Envelope, Source};
use upap_runtime::{Pose, PuppetBackend, Runtime};

#[test]
fn inspects_model3_and_detects_split_eyes() {
    let dir = std::env::temp_dir().join("upap-live2d-model");
    let _ = std::fs::create_dir_all(&dir);
    std::fs::write(
        dir.join("hiyori.model3.json"),
        r#"{
          "FileReferences": {
            "Moc": "Hiyori.moc3",
            "DisplayInfo": "Hiyori.cdi3.json",
            "Expressions": [{ "Name": "happy", "File": "happy.exp3.json" }]
          },
          "Groups": [{ "Name": "EyeBlink", "Ids": ["ParamEyeLOpen", "ParamEyeROpen"] }]
        }"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("Hiyori.cdi3.json"),
        r#"{ "Parameters": [{ "Id": "ParamAngleX" }, { "Id": "ParamEyeLOpen" }, { "Id": "ParamEyeROpen" }] }"#,
    )
    .unwrap();
    let info = inspect_live2d(&dir).unwrap();
    assert_eq!(info.name, "Hiyori");
    assert!(info.split_eyes);
    assert!(info.expressions.iter().any(|item| item == "happy"));
    let puppet =
        Live2dPuppet::from_model_path(&dir, upap_adapter_live2d::default_mapping()).unwrap();
    assert!(puppet.capabilities().channel("eye.left.open").is_some());
    assert!(puppet.capabilities().action("expression.happy").is_some());
    assert!(puppet.capabilities().action("expression.sad").is_none());
    assert!(puppet.capabilities().channel("mouth.open").is_none());
    assert!(!puppet
        .capabilities()
        .degrade
        .iter()
        .any(|rule| rule.from == "mouth.aa"));
}

#[test]
fn loads_default_mapping_file() {
    let mapping = Mapping::from_path("mapping.default.json").expect("mapping file");
    assert_eq!(mapping.channels["head.yaw"].native, "ParamAngleX");
}

#[test]
fn maps_yaw_to_live2d_parameter() {
    let mut puppet = Live2dPuppet::demo();
    let mut channels = BTreeMap::new();
    channels.insert("head.yaw".into(), 12.0);
    puppet.apply_pose(&Pose {
        channels,
        expression: None,
        action: None,
    });
    assert_eq!(puppet.native_snapshot()["ParamAngleX"], 12.0);
}

#[test]
fn live2d_matches_core_suite() {
    upap_runtime::run_core_suite(|| Box::new(Live2dPuppet::demo()));
    upap_runtime::run_linked_suite(|| Box::new(Live2dPuppet::linked_eyes()));
}

#[test]
fn inspect_omits_missing_mouth_form() {
    let dir = std::env::temp_dir().join("upap-live2d-partial");
    let _ = std::fs::create_dir_all(&dir);
    std::fs::write(
        dir.join("partial.model3.json"),
        r#"{
          "FileReferences": {
            "Moc": "Partial.moc3",
            "DisplayInfo": "Partial.cdi3.json"
          },
          "Groups": [{ "Name": "EyeBlink", "Ids": ["ParamEyeLOpen", "ParamEyeROpen"] }]
        }"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("Partial.cdi3.json"),
        r#"{ "Parameters": [
            { "Id": "ParamAngleX" }, { "Id": "ParamAngleY" }, { "Id": "ParamAngleZ" },
            { "Id": "ParamEyeLOpen" }, { "Id": "ParamEyeROpen" },
            { "Id": "ParamEyeBallX" }, { "Id": "ParamEyeBallY" },
            { "Id": "ParamMouthOpenY" }
        ] }"#,
    )
    .unwrap();
    let puppet =
        Live2dPuppet::from_model_path(&dir, upap_adapter_live2d::default_mapping()).unwrap();
    assert!(puppet.capabilities().channel("mouth.open").is_some());
    assert!(puppet.capabilities().channel("mouth.form").is_none());
    assert!(puppet
        .capabilities()
        .degrade
        .iter()
        .any(|rule| rule.from == "mouth.aa" && rule.to == "mouth.open"));
}

#[test]
fn host_can_wink_without_native_names() {
    let mut runtime = Runtime::new(Box::new(Live2dPuppet::demo()));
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
    assert!(runtime.native_snapshot()["ParamEyeLOpen"] < 0.2);
}

#[test]
fn cubism_sink_receives_standard_parameters() {
    let mut puppet = Live2dPuppet::demo();
    let mut channels = BTreeMap::new();
    channels.insert("head.yaw".into(), 12.0);
    puppet.apply_pose(&Pose {
        channels,
        expression: Some("expression.happy".into()),
        action: None,
    });
    let snapshot = puppet.cubism_snapshot();
    assert_eq!(snapshot.parameters["ParamAngleX"], 12.0);
    assert_eq!(snapshot.expressions["exp_happy"], 1.0);
    let path = std::env::temp_dir().join("upap-cubism-snapshot.json");
    snapshot.write_path(&path).unwrap();
    let written = std::fs::read_to_string(path).unwrap();
    assert!(written.contains("ParamAngleX"));
}
