use serde_json::json;
use upap_adapter_sdk::{face_capabilities, MappedPuppet, Mapping};
use upap_proto::{Envelope, Source};
use upap_runtime::{PuppetBackend, Runtime};

fn mapping() -> Mapping {
    Mapping::from_json(
        r#"{
          "backend": "custom",
          "channels": {
            "head.yaw": { "native": "Yaw", "scale": 1.0 },
            "mouth.aa": { "native": "A", "scale": 1.0 },
            "mouth.ih": { "native": "I", "scale": 1.0 },
            "mouth.open": { "native": "Open", "scale": 1.0 }
          },
          "actions": { "nod": { "native": "clip.nod" } },
          "expressions": { "expression.happy": { "native": "happy" } }
        }"#,
    )
    .unwrap()
}

#[test]
fn mapped_puppet_drives_native_names() {
    let capabilities = face_capabilities("custom", "Custom", "custom", true, true);
    let mut runtime = Runtime::new(Box::new(MappedPuppet::new(capabilities, mapping())));
    runtime.handle(Envelope::new(
        "h",
        "hello",
        json!({"role":"controller","protocol":"upap","version":"1.0","source": Source::Ai}),
    ));
    runtime.handle(Envelope::new(
        "c",
        "channel.set",
        json!({ "values": { "head.yaw": 7.0, "mouth.aa": 0.8 } }),
    ));
    let native = runtime.native_snapshot();
    assert_eq!(native["Yaw"], 7.0);
    assert!((native["A"] - 0.8).abs() < 0.001);
}

#[test]
fn mapped_puppet_declares_viseme_mutex() {
    let puppet = MappedPuppet::new(
        face_capabilities("custom", "Custom", "custom", true, true),
        mapping(),
    );
    let capabilities = puppet.capabilities();
    let group = capabilities
        .mutex_group_for_channel("mouth.aa")
        .expect("viseme mutex");
    assert_eq!(group.id, "mouth.viseme");
    assert!(group.channels.iter().any(|item| item == "mouth.ih"));
}
