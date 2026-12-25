use serde_json::json;
use std::collections::BTreeMap;
use upap_adapter_live2d::{Live2dPuppet, Mapping};
use upap_proto::{Envelope, Source};
use upap_runtime::{Pose, PuppetBackend, Runtime};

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
