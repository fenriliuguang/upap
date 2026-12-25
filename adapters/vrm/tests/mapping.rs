use serde_json::json;
use std::collections::BTreeMap;
use upap_adapter_vrm::VrmPuppet;
use upap_proto::{Envelope, Source};
use upap_runtime::{Pose, PuppetBackend, Runtime};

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
