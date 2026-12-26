use crate::{FakePuppet, PuppetBackend, Runtime};
use serde_json::json;
use upap_proto::{DegradeRule, Envelope, Source};

fn hello(runtime: &mut Runtime, source: Source) {
    let result = runtime.handle(Envelope::new(
        "hello",
        "hello",
        json!({
            "role": "controller",
            "protocol": "upap",
            "version": "1.0",
            "name": "suite",
            "source": source,
        }),
    ));
    assert_eq!(result.replies[0].ty, "welcome");
}

fn request(runtime: &mut Runtime, id: &str, ty: &str, payload: serde_json::Value) -> Envelope {
    runtime.handle(Envelope::new(id, ty, payload)).replies[0].clone()
}

pub fn run_core_suite(make: impl Fn() -> Box<dyn PuppetBackend>) {
    rejects_control_before_hello(make());
    welcome_includes_capabilities(make());
    nod_moves_head_then_finishes(make());
    derived_wink_and_tilt(make());
    unknown_channel_is_rejected(make());
    speech_and_interrupt(make());
    manual_overrides_ai(make());
    wink_suppresses_idle_blink_on_the_other_eye(make());
    channel_set_survives_action(make());
    last_controller_disconnect_returns_to_idle(make());
    two_controllers_keep_independent_sessions(make());
    lipsync_uses_controller_layer_when_higher(make());
    hello_rejects_wrong_version(make());
    unknown_action_is_unsupported(make());
    speech_interrupt_resets_owned_mouth(make());
    unknown_type_is_rejected(make());
    bye_ends_session(make());
    mutex_group_later_write_wins(make());
    mutex_group_request_conflict(make());
    mutex_group_cross_layer_masks_loser(make());
}

pub fn run_linked_suite(make: impl Fn() -> Box<dyn PuppetBackend>) {
    linked_eyes_degrade_wink(make());
}

pub fn run_fake_suite() {
    run_core_suite(|| Box::new(FakePuppet::full()));
    run_linked_suite(|| Box::new(FakePuppet::linked_eyes()));
    stream_requires_profile();
    stream_applies_when_declared();
    action_degrade_when_declared();
    viseme_channels_drive_mouth();
    viseme_degrades_to_mouth_open();
    alias_plays_declared_action();
    overlapping_listen_and_speak();
    backchannel_interrupt_keeps_listening();
    puppet_replace_emits_changed();
    derive_disallowed_rejects_track();
    empty_local_motion_skips_idle_blink();
    stream_ack_none_omits_ok();
}

fn rejects_control_before_hello(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
    let reply = request(&mut runtime, "1", "state.get", json!({}));
    assert_eq!(reply.ty, "error");
    assert_eq!(reply.payload["code"], "session_required");
}

fn welcome_includes_capabilities(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
    hello(&mut runtime, Source::Ai);
    let reply = request(&mut runtime, "2", "capabilities.get", json!({}));
    assert_eq!(reply.ty, "capabilities");
    assert!(reply.payload["channels"]
        .as_array()
        .unwrap()
        .iter()
        .any(|item| item["id"] == "head.yaw"));
    let nod = reply.payload["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == "nod")
        .expect("nod");
    assert!(!nod["description"].as_str().unwrap().is_empty());
    assert!(nod["aliases"]
        .as_array()
        .unwrap()
        .iter()
        .any(|item| item == "yes"));
    assert_eq!(reply.payload["derive"]["allowed"], true);
    assert!(reply.payload["localMotion"]
        .as_array()
        .unwrap()
        .iter()
        .any(|item| item == "blink"));
}

fn nod_moves_head_then_finishes(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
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

fn derived_wink_and_tilt(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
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

fn unknown_channel_is_rejected(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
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

fn speech_and_interrupt(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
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

fn manual_overrides_ai(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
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

fn wink_suppresses_idle_blink_on_the_other_eye(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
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

fn channel_set_survives_action(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
    hello(&mut runtime, Source::Ai);
    request(
        &mut runtime,
        "2",
        "channel.set",
        json!({ "values": { "head.yaw": 11.0 } }),
    );
    request(
        &mut runtime,
        "3",
        "action.play",
        json!({ "action": "nod", "interrupt": true }),
    );
    runtime.tick(700);
    let snap = runtime.snapshot();
    assert!((snap.channels["head.yaw"] - 11.0).abs() < 0.001);
    assert_eq!(snap.owners["head.yaw"], "ai");
}

fn last_controller_disconnect_returns_to_idle(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
    hello(&mut runtime, Source::Ai);
    request(
        &mut runtime,
        "2",
        "speech.set",
        json!({ "state": "speaking", "mouthOpen": 0.8 }),
    );
    let events = runtime.disconnect("local");
    assert!(events
        .iter()
        .any(|event| event.payload["name"] == "speech.changed"));
    let snap = runtime.snapshot();
    assert_eq!(snap.speech, "idle");
    assert_eq!(runtime.session_count(), 0);
}

fn two_controllers_keep_independent_sessions(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
    let first = runtime.handle_on(
        "inspector",
        Envelope::new(
            "h1",
            "hello",
            json!({
                "role": "controller",
                "protocol": "upap",
                "version": "1.0",
                "name": "inspector",
                "source": "manual",
            }),
        ),
    );
    let second = runtime.handle_on(
        "ai",
        Envelope::new(
            "h2",
            "hello",
            json!({
                "role": "controller",
                "protocol": "upap",
                "version": "1.0",
                "name": "ai",
                "source": "ai",
            }),
        ),
    );
    assert_eq!(first.replies[0].ty, "welcome");
    assert_eq!(second.replies[0].ty, "welcome");
    assert_eq!(runtime.session_count(), 2);
    runtime.handle_on(
        "ai",
        Envelope::new(
            "a1",
            "channel.set",
            json!({ "values": { "head.yaw": 9.0 } }),
        ),
    );
    runtime.handle_on(
        "inspector",
        Envelope::new(
            "m1",
            "channel.set",
            json!({ "values": { "head.yaw": -4.0 } }),
        ),
    );
    let snap = runtime.snapshot();
    assert!((snap.channels["head.yaw"] + 4.0).abs() < 0.001);
    assert_eq!(snap.owners["head.yaw"], "manual");
    runtime.disconnect("inspector");
    let snap = runtime.snapshot();
    assert!((snap.channels["head.yaw"] - 9.0).abs() < 0.001);
    assert_eq!(snap.owners["head.yaw"], "ai");
}

fn lipsync_uses_controller_layer_when_higher(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
    hello(&mut runtime, Source::Ai);
    request(
        &mut runtime,
        "2",
        "speech.set",
        json!({ "state": "speaking", "mouthOpen": 0.4, "mouthForm": 0.3 }),
    );
    let snap = runtime.snapshot();
    assert_eq!(snap.owners["mouth.open"], "ai");
    assert_eq!(snap.owners["mouth.form"], "ai");
}

fn linked_eyes_degrade_wink(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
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

fn hello_rejects_wrong_version(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
    let reply = runtime
        .handle(Envelope::new(
            "hello",
            "hello",
            json!({
                "role": "controller",
                "protocol": "upap",
                "version": "0.9",
                "name": "suite",
                "source": "ai",
            }),
        ))
        .replies[0]
        .clone();
    assert_eq!(reply.ty, "error");
    assert_eq!(reply.payload["code"], "rejected");
}

fn unknown_action_is_unsupported(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
    hello(&mut runtime, Source::Ai);
    let reply = request(
        &mut runtime,
        "2",
        "action.play",
        json!({ "action": "backflip" }),
    );
    assert_eq!(reply.ty, "error");
    assert_eq!(reply.payload["code"], "unsupported_capability");
}

fn speech_interrupt_resets_owned_mouth(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
    hello(&mut runtime, Source::Ai);
    request(
        &mut runtime,
        "2",
        "speech.set",
        json!({ "state": "speaking", "mouthOpen": 0.8, "mouthForm": 0.4 }),
    );
    request(&mut runtime, "3", "interrupt", json!({ "scope": "speech" }));
    let snap = runtime.snapshot();
    assert_eq!(snap.speech, "idle");
    assert!(snap.channels["mouth.open"] < 0.05);
    assert!(snap.channels["mouth.form"].abs() < 0.05);
    assert_eq!(snap.owners["mouth.open"], "idle");
}

fn unknown_type_is_rejected(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
    hello(&mut runtime, Source::Ai);
    let reply = request(&mut runtime, "2", "puppet.dance", json!({}));
    assert_eq!(reply.ty, "error");
    assert_eq!(reply.payload["code"], "unknown_type");
}

fn bye_ends_session(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
    hello(&mut runtime, Source::Ai);
    let reply = request(&mut runtime, "2", "bye", json!({}));
    assert_eq!(reply.ty, "ok");
    assert_eq!(runtime.session_count(), 0);
    let after = request(&mut runtime, "3", "state.get", json!({}));
    assert_eq!(after.payload["code"], "session_required");
}

fn stream_applies_when_declared() {
    let mut runtime = Runtime::new(Box::new(FakePuppet::full()));
    hello(&mut runtime, Source::Tracking);
    let result = runtime.handle(Envelope::new(
        "2",
        "channel.stream",
        json!({ "values": { "gaze.x": 0.4 }, "seq": 1, "clockMs": 16 }),
    ));
    assert!(result.replies.iter().all(|item| item.ty != "error"));
    let snap = runtime.snapshot();
    assert!((snap.channels["gaze.x"] - 0.4).abs() < 0.001);
    let stale = runtime.handle(Envelope::new(
        "3",
        "channel.stream",
        json!({ "values": { "gaze.x": 0.1 }, "seq": 1, "clockMs": 8 }),
    ));
    assert!(stale.replies.iter().all(|item| item.ty != "error"));
    assert!((runtime.snapshot().channels["gaze.x"] - 0.4).abs() < 0.001);
}

fn viseme_channels_drive_mouth() {
    let mut runtime = Runtime::new(Box::new(FakePuppet::full()));
    hello(&mut runtime, Source::Ai);
    if runtime.capabilities().channel("mouth.aa").is_none() {
        return;
    }
    let reply = request(
        &mut runtime,
        "2",
        "channel.set",
        json!({ "values": { "mouth.aa": 0.9 } }),
    );
    assert_eq!(reply.ty, "ok");
    assert!((runtime.snapshot().channels["mouth.aa"] - 0.9).abs() < 0.001);
}

fn viseme_degrades_to_mouth_open() {
    let mut puppet = FakePuppet::full();
    puppet
        .capabilities_mut()
        .channels
        .retain(|channel| channel.id != "mouth.aa");
    puppet.capabilities_mut().degrade.push(DegradeRule {
        from: "mouth.aa".into(),
        to: "mouth.open".into(),
    });
    let mut runtime = Runtime::new(Box::new(puppet));
    hello(&mut runtime, Source::Ai);
    let result = runtime.handle(Envelope::new(
        "2",
        "channel.set",
        json!({ "values": { "mouth.aa": 0.7 } }),
    ));
    assert_eq!(result.replies[0].ty, "ok");
    assert!(result
        .replies
        .iter()
        .any(|item| item.ty == "event" && item.payload["name"] == "degraded"));
    assert!((runtime.snapshot().channels["mouth.open"] - 0.7).abs() < 0.001);
}

fn mutex_group_later_write_wins(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
    if runtime
        .capabilities()
        .mutex_group_for_channel("mouth.aa")
        .is_none()
        || runtime.capabilities().channel("mouth.ih").is_none()
    {
        return;
    }
    hello(&mut runtime, Source::Ai);
    let first = request(
        &mut runtime,
        "2",
        "channel.set",
        json!({ "values": { "mouth.aa": 0.9 } }),
    );
    assert_eq!(first.ty, "ok");
    let second = request(
        &mut runtime,
        "3",
        "channel.set",
        json!({ "values": { "mouth.ih": 0.6 } }),
    );
    assert_eq!(second.ty, "ok");
    let snap = runtime.snapshot();
    assert!((snap.channels["mouth.ih"] - 0.6).abs() < 0.001);
    assert!(snap.channels["mouth.aa"] < 0.05);
    assert_eq!(snap.owners["mouth.ih"], "ai");
}

fn mutex_group_request_conflict(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
    if runtime
        .capabilities()
        .mutex_group_for_channel("mouth.aa")
        .is_none()
        || runtime.capabilities().channel("mouth.ih").is_none()
    {
        return;
    }
    hello(&mut runtime, Source::Ai);
    let reply = request(
        &mut runtime,
        "2",
        "channel.set",
        json!({ "values": { "mouth.aa": 0.8, "mouth.ih": 0.3 } }),
    );
    assert_eq!(reply.ty, "error");
    assert_eq!(reply.payload["code"], "conflict");
    assert_eq!(reply.payload["details"]["group"], "mouth.viseme");
    let track = request(
        &mut runtime,
        "3",
        "track.submit",
        json!({
            "trackId": "two-visemes",
            "keys": [
                { "tMs": 0, "channel": "mouth.aa", "value": 0.7 },
                { "tMs": 0, "channel": "mouth.ih", "value": 0.4 }
            ]
        }),
    );
    assert_eq!(track.ty, "error");
    assert_eq!(track.payload["code"], "conflict");
}

fn mutex_group_cross_layer_masks_loser(backend: Box<dyn PuppetBackend>) {
    let mut runtime = Runtime::new(backend);
    if runtime
        .capabilities()
        .mutex_group_for_channel("mouth.aa")
        .is_none()
        || runtime.capabilities().channel("mouth.ih").is_none()
    {
        return;
    }
    runtime.handle_on(
        "ai",
        Envelope::new(
            "h-ai",
            "hello",
            json!({
                "role": "controller",
                "protocol": "upap",
                "version": "1.0",
                "name": "ai",
                "source": "ai",
            }),
        ),
    );
    runtime.handle_on(
        "manual",
        Envelope::new(
            "h-manual",
            "hello",
            json!({
                "role": "controller",
                "protocol": "upap",
                "version": "1.0",
                "name": "manual",
                "source": "manual",
            }),
        ),
    );
    runtime.handle_on(
        "ai",
        Envelope::new(
            "a1",
            "channel.set",
            json!({ "values": { "mouth.aa": 0.85 } }),
        ),
    );
    runtime.handle_on(
        "manual",
        Envelope::new(
            "m1",
            "channel.set",
            json!({ "values": { "mouth.ih": 0.5 } }),
        ),
    );
    let snap = runtime.snapshot();
    assert!((snap.channels["mouth.ih"] - 0.5).abs() < 0.001);
    assert!(snap.channels["mouth.aa"] < 0.05);
    assert_eq!(snap.owners["mouth.ih"], "manual");
    runtime.disconnect("manual");
    let restored = runtime.snapshot();
    assert!((restored.channels["mouth.aa"] - 0.85).abs() < 0.001);
    assert_eq!(restored.owners["mouth.aa"], "ai");
}

fn action_degrade_when_declared() {
    let mut puppet = FakePuppet::full();
    puppet
        .capabilities_mut()
        .actions
        .retain(|action| action.id != "wave");
    puppet.capabilities_mut().degrade.push(DegradeRule {
        from: "wave".into(),
        to: "shake".into(),
    });
    let mut runtime = Runtime::new(Box::new(puppet));
    hello(&mut runtime, Source::Ai);
    let result = runtime.handle(Envelope::new(
        "2",
        "action.play",
        json!({ "action": "wave" }),
    ));
    assert_eq!(result.replies[0].ty, "event");
    assert_eq!(result.replies[0].payload["name"], "degraded");
    assert_eq!(result.replies[1].ty, "ok");
    assert_eq!(result.replies[1].payload["action"], "shake");
}

fn alias_plays_declared_action() {
    let mut runtime = Runtime::new(Box::new(FakePuppet::full()));
    hello(&mut runtime, Source::Ai);
    let reply = request(
        &mut runtime,
        "2",
        "action.play",
        json!({ "action": "yes", "interrupt": true }),
    );
    assert_eq!(reply.ty, "ok");
    assert_eq!(reply.payload["action"], "nod");
}

fn overlapping_listen_and_speak() {
    let mut runtime = Runtime::new(Box::new(FakePuppet::full()));
    hello(&mut runtime, Source::Ai);
    let reply = request(
        &mut runtime,
        "2",
        "speech.set",
        json!({
            "listening": true,
            "speaking": true,
            "mouthOpen": 0.55
        }),
    );
    assert_eq!(reply.ty, "ok");
    let snap = runtime.snapshot();
    assert_eq!(snap.speech, "speaking");
    assert!(snap.speech_flags.listening);
    assert!(snap.speech_flags.speaking);
    assert!((snap.channels["mouth.open"] - 0.55).abs() < 0.001);
    request(
        &mut runtime,
        "3",
        "speech.set",
        json!({ "listening": true, "speaking": false }),
    );
    let after = runtime.snapshot();
    assert!(after.speech_flags.listening);
    assert!(!after.speech_flags.speaking);
    assert!((after.channels["mouth.open"] - 0.55).abs() < 0.001);
}

fn backchannel_interrupt_keeps_listening() {
    let mut runtime = Runtime::new(Box::new(FakePuppet::full()));
    hello(&mut runtime, Source::Ai);
    request(
        &mut runtime,
        "2",
        "speech.set",
        json!({ "listening": true, "backchannel": true, "mouthOpen": 0.3 }),
    );
    request(
        &mut runtime,
        "3",
        "interrupt",
        json!({ "scope": "backchannel" }),
    );
    let snap = runtime.snapshot();
    assert!(snap.speech_flags.listening);
    assert!(!snap.speech_flags.backchannel);
    assert!((snap.channels["mouth.open"] - 0.3).abs() < 0.001);
}

fn puppet_replace_emits_changed() {
    let mut runtime = Runtime::new(Box::new(FakePuppet::full()));
    hello(&mut runtime, Source::Ai);
    request(
        &mut runtime,
        "2",
        "action.play",
        json!({ "action": "nod", "interrupt": true }),
    );
    let events = runtime.replace_backend(Box::new(FakePuppet::linked_eyes()));
    assert_eq!(events[0].payload["name"], "puppet.changed");
    assert_eq!(runtime.capabilities().puppet.id, "fake-linked-eyes");
    assert!(runtime.snapshot().action.is_none());
    let reply = request(
        &mut runtime,
        "3",
        "channel.set",
        json!({ "values": { "eye.left.open": 0.0 } }),
    );
    assert_eq!(reply.ty, "ok");
}

fn derive_disallowed_rejects_track() {
    let mut puppet = FakePuppet::full();
    puppet.capabilities_mut().derive.allowed = false;
    let mut runtime = Runtime::new(Box::new(puppet));
    hello(&mut runtime, Source::Ai);
    let reply = request(
        &mut runtime,
        "2",
        "track.submit",
        json!({
            "trackId": "blocked",
            "keys": [{ "tMs": 0, "channel": "head.roll", "value": 4.0 }]
        }),
    );
    assert_eq!(reply.ty, "error");
    assert_eq!(reply.payload["code"], "unsupported_capability");
}

fn empty_local_motion_skips_idle_blink() {
    let mut puppet = FakePuppet::full();
    puppet.capabilities_mut().local_motion.clear();
    let mut runtime = Runtime::new(Box::new(puppet));
    hello(&mut runtime, Source::Ai);
    runtime.tick(16);
    let snap = runtime.snapshot();
    assert!((snap.channels["eye.left.open"] - 1.0).abs() < 0.001);
    assert_eq!(snap.owners["eye.left.open"], "idle");
}

fn stream_ack_none_omits_ok() {
    let mut runtime = Runtime::new(Box::new(FakePuppet::full()));
    hello(&mut runtime, Source::Tracking);
    let result = runtime.handle(Envelope::new(
        "2",
        "channel.stream",
        json!({ "values": { "gaze.x": 0.2 }, "seq": 1, "clockMs": 16 }),
    ));
    assert!(result.replies.iter().all(|item| item.ty != "ok"));
    assert!((runtime.snapshot().channels["gaze.x"] - 0.2).abs() < 0.001);
}
