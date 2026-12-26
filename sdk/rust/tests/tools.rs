use upap_proto::{
    core_actions, default_channel, Capabilities, DeriveDecl, PuppetInfo, SpeechDecl, StreamAck,
};
use upap_sdk::capability_tools;

#[test]
fn capability_tools_follow_declared_actions_and_channels() {
    let capabilities = Capabilities {
        puppet: PuppetInfo {
            id: "demo".into(),
            name: "Demo".into(),
            backend: "fake".into(),
            profiles: vec!["core".into()],
        },
        actions: core_actions(),
        channels: vec![default_channel("head.yaw"), default_channel("mouth.open")],
        speech: SpeechDecl {
            states: vec!["idle".into(), "speaking".into()],
            mouth: vec!["amplitude".into()],
        },
        degrade: vec![],
        mutex_groups: vec![],
        extensions: vec![],
        derive: DeriveDecl::default(),
        local_motion: vec![],
        stream_ack: StreamAck::Ok,
    };
    let tools = capability_tools(&capabilities);
    let names: Vec<&str> = tools
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    assert!(names.contains(&"upap.play"));
    assert!(names.contains(&"upap.set"));
    assert!(names.contains(&"upap.speak"));
    let play = tools
        .iter()
        .find(|tool| tool["name"] == "upap.play")
        .unwrap();
    assert!(play["parameters"]["properties"]["action"]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .any(|item| item == "nod"));
    assert!(play["catalog"]
        .as_array()
        .unwrap()
        .iter()
        .any(|item| item["id"] == "nod" && item["description"].as_str().unwrap().contains("nod")));
}
