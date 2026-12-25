use serde_json::json;
use upap_proto::{Envelope, Source};
use upap_runtime::{FakePuppet, Runtime};

fn hello(runtime: &mut Runtime, source: Source) {
    let result = runtime.handle(Envelope::new(
        "hello",
        "hello",
        json!({
            "role": "controller",
            "protocol": "upap",
            "version": "1.0",
            "name": "test",
            "source": source,
        }),
    ));
    assert_eq!(result.replies[0].ty, "welcome");
}

fn request(runtime: &mut Runtime, id: &str, ty: &str, payload: serde_json::Value) -> Envelope {
    runtime.handle(Envelope::new(id, ty, payload)).replies[0].clone()
}

#[test]
fn rejects_control_before_hello() {
    let mut runtime = Runtime::new(Box::new(FakePuppet::full()));
    let reply = request(&mut runtime, "1", "state.get", json!({}));
    assert_eq!(reply.ty, "error");
    assert_eq!(reply.payload["code"], "session_required");
}

#[test]
fn welcome_includes_capabilities() {
    let mut runtime = Runtime::new(Box::new(FakePuppet::full()));
    hello(&mut runtime, Source::Ai);
    let reply = request(&mut runtime, "2", "capabilities.get", json!({}));
    assert_eq!(reply.ty, "capabilities");
    assert!(reply.payload["channels"]
        .as_array()
        .unwrap()
        .iter()
        .any(|item| item["id"] == "head.yaw"));
}

#[test]
fn nod_moves_head_then_finishes() {
    let mut runtime = Runtime::new(Box::new(FakePuppet::full()));
    hello(&mut runtime, Source::Ai);
    let reply = request(&mut runtime, "2", "action.play", json!({ "action": "nod" }));
    assert_eq!(reply.ty, "ok");
    runtime.tick(300);
    let mid = runtime.snapshot();
    assert!(mid.channels["head.pitch"] < -5.0);
    let events = runtime.tick(400);
    assert!(events
        .iter()
        .any(|event| event.payload["name"] == "action.finished"));
    assert!(runtime.snapshot().action.is_none());
}

#[test]
fn derived_wink_and_tilt() {
    let mut runtime = Runtime::new(Box::new(FakePuppet::full()));
    hello(&mut runtime, Source::Ai);
    let reply = request(
        &mut runtime,
        "2",
        "track.submit",
        json!({
            "trackId": "wink-tilt",
            "keys": [
                { "tMs": 0, "channel": "eye.left.open", "value": 1.0 },
                { "tMs": 120, "channel": "eye.left.open", "value": 0.0, "ease": "easeInOut" },
                { "tMs": 0, "channel": "head.roll", "value": 0.0 },
                { "tMs": 200, "channel": "head.roll", "value": 8.0, "ease": "easeOut" }
            ]
        }),
    );
    assert_eq!(reply.ty, "ok");
    runtime.tick(120);
    let snap = runtime.snapshot();
    assert!(snap.channels["eye.left.open"] < 0.2);
    runtime.tick(70);
    let snap = runtime.snapshot();
    assert!(snap.channels["head.roll"] > 6.0);
}

#[test]
fn linked_eyes_degrade_wink() {
    let mut runtime = Runtime::new(Box::new(FakePuppet::linked_eyes()));
    hello(&mut runtime, Source::Ai);
    let result = runtime.handle(Envelope::new(
        "2",
        "track.submit",
        json!({
            "trackId": "wink",
            "keys": [
                { "tMs": 0, "channel": "eye.left.open", "value": 1.0 },
                { "tMs": 100, "channel": "eye.left.open", "value": 0.0 }
            ]
        }),
    ));
    assert_eq!(result.replies[0].ty, "ok");
    assert!(result
        .replies
        .iter()
        .any(|item| item.ty == "event" && item.payload["name"] == "degraded"));
    runtime.tick(90);
    assert!(runtime.snapshot().channels["eye.open"] < 0.2);
}

#[test]
fn unknown_channel_is_rejected() {
    let mut runtime = Runtime::new(Box::new(FakePuppet::full()));
    hello(&mut runtime, Source::Ai);
    let reply = request(
        &mut runtime,
        "2",
        "channel.set",
        json!({ "values": { "tail.wag": 1.0 } }),
    );
    assert_eq!(reply.ty, "error");
    assert_eq!(reply.payload["code"], "unsupported_capability");
}

#[test]
fn speech_and_interrupt() {
    let mut runtime = Runtime::new(Box::new(FakePuppet::full()));
    hello(&mut runtime, Source::Ai);
    let reply = request(
        &mut runtime,
        "2",
        "speech.set",
        json!({ "state": "speaking", "mouthOpen": 0.7 }),
    );
    assert_eq!(reply.ty, "ok");
    assert_eq!(runtime.snapshot().speech, "speaking");
    assert!((runtime.snapshot().channels["mouth.open"] - 0.7).abs() < 0.001);
    request(&mut runtime, "3", "interrupt", json!({ "scope": "all" }));
    let snap = runtime.snapshot();
    assert_eq!(snap.speech, "idle");
    assert!(snap.channels["mouth.open"] < 0.05);
}

#[test]
fn manual_overrides_ai() {
    let mut runtime = Runtime::new(Box::new(FakePuppet::full()));
    hello(&mut runtime, Source::Ai);
    request(
        &mut runtime,
        "2",
        "channel.set",
        json!({ "values": { "head.yaw": 10.0 } }),
    );
    request(
        &mut runtime,
        "3",
        "channel.set",
        json!({ "priority": "manual", "values": { "head.yaw": -8.0 } }),
    );
    let snap = runtime.snapshot();
    assert!((snap.channels["head.yaw"] + 8.0).abs() < 0.001);
    assert_eq!(snap.owners["head.yaw"], "manual");
}

#[test]
fn wink_suppresses_idle_blink_on_the_other_eye() {
    let mut runtime = Runtime::new(Box::new(FakePuppet::full()));
    hello(&mut runtime, Source::Ai);
    request(
        &mut runtime,
        "2",
        "track.submit",
        json!({
            "trackId": "wink",
            "keys": [
                { "tMs": 0, "channel": "eye.left.open", "value": 1.0 },
                { "tMs": 200, "channel": "eye.left.open", "value": 0.0 }
            ]
        }),
    );
    runtime.tick(80);
    let snap = runtime.snapshot();
    assert_eq!(snap.owners["eye.left.open"], "ai");
    assert!((snap.channels["eye.right.open"] - 1.0).abs() < 0.001);
}

#[test]
fn stream_requires_profile() {
    let mut runtime = Runtime::new(Box::new(FakePuppet::without_stream()));
    hello(&mut runtime, Source::Tracking);
    let reply = request(
        &mut runtime,
        "2",
        "channel.stream",
        json!({ "values": { "gaze.x": 0.3 } }),
    );
    assert_eq!(reply.ty, "error");
    assert_eq!(reply.payload["code"], "unsupported_capability");
}
