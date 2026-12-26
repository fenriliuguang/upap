use serde_json::json;
use upap::{ServerConfig, SharedRuntime};
use upap_adapter_live2d::Live2dPuppet;
use upap_adapter_vrm::VrmPuppet;
use upap_proto::Source;
use upap_sdk::Client;

#[tokio::test]
async fn sdk_drives_live2d_over_websocket() {
    let port = 18991;
    tokio::spawn(async move {
        let _ = upap::serve(
            Box::new(Live2dPuppet::demo()),
            ServerConfig {
                host: "127.0.0.1".into(),
                port,
            },
        )
        .await;
    });
    tokio::time::sleep(std::time::Duration::from_millis(150)).await;

    let url = format!("ws://127.0.0.1:{port}/upap/v1");
    let mut client = Client::connect(&url, "ws-test", Source::Ai)
        .await
        .expect("connect");
    assert_eq!(client.welcome.capabilities.puppet.backend, "live2d");

    let speak = client
        .request(
            "speech.set",
            json!({ "state": "speaking", "mouthOpen": 0.55 }),
        )
        .await
        .unwrap();
    assert_eq!(speak.ty, "ok");

    let wink = client
        .request(
            "track.submit",
            json!({
                "trackId": "wink",
                "keys": [
                    { "tMs": 0, "channel": "eye.left.open", "value": 1.0 },
                    { "tMs": 120, "channel": "eye.left.open", "value": 0.0 }
                ]
            }),
        )
        .await
        .unwrap();
    assert_eq!(wink.ty, "ok");
    tokio::time::sleep(std::time::Duration::from_millis(80)).await;
    let state = client.state().await.unwrap();
    assert_eq!(state["speech"], "speaking");
    assert!(state["channels"]["eye.left.open"].as_f64().unwrap() < 0.5);
    assert_eq!(state["owners"]["eye.left.open"], "ai");

    client
        .request("interrupt", json!({ "scope": "all" }))
        .await
        .unwrap();
    let state = client.state().await.unwrap();
    assert_eq!(state["speech"], "idle");
}

#[tokio::test]
async fn disconnect_returns_puppet_to_idle() {
    let port = 18993;
    tokio::spawn(async move {
        let _ = upap::serve(
            Box::new(Live2dPuppet::demo()),
            ServerConfig {
                host: "127.0.0.1".into(),
                port,
            },
        )
        .await;
    });
    tokio::time::sleep(std::time::Duration::from_millis(150)).await;

    let url = format!("ws://127.0.0.1:{port}/upap/v1");
    let mut client = Client::connect(&url, "bye-test", Source::Ai)
        .await
        .expect("connect");
    client
        .request(
            "speech.set",
            json!({ "state": "speaking", "mouthOpen": 0.8 }),
        )
        .await
        .unwrap();
    let events = client.drain_events();
    assert!(events
        .iter()
        .any(|event| event.payload["name"] == "puppet.ready"));
    client.close().await.unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(80)).await;

    let mut again = Client::connect(&url, "bye-test-2", Source::Ai)
        .await
        .expect("reconnect");
    let state = again.state().await.unwrap();
    assert_eq!(state["speech"], "idle");
}

#[tokio::test]
async fn rejects_wrong_hello_version_and_binary_frames() {
    let port = 18994;
    tokio::spawn(async move {
        let _ = upap::serve(
            Box::new(Live2dPuppet::demo()),
            ServerConfig {
                host: "127.0.0.1".into(),
                port,
            },
        )
        .await;
    });
    tokio::time::sleep(std::time::Duration::from_millis(150)).await;

    let url = format!("ws://127.0.0.1:{port}/upap/v1");
    let (mut ws, _) = tokio_tungstenite::connect_async(&url).await.unwrap();
    use futures_util::{SinkExt, StreamExt};
    ws.send(tokio_tungstenite::tungstenite::Message::Text(
        serde_json::json!({
            "v": 1,
            "id": "h1",
            "type": "hello",
            "payload": {
                "role": "controller",
                "protocol": "upap",
                "version": "0.9",
                "name": "bad-version",
                "source": "ai"
            }
        })
        .to_string(),
    ))
    .await
    .unwrap();
    let reply = ws.next().await.unwrap().unwrap();
    let envelope: upap_proto::Envelope = serde_json::from_str(reply.to_text().unwrap()).unwrap();
    assert_eq!(envelope.ty, "error");
    assert_eq!(envelope.payload["code"], "rejected");

    ws.send(tokio_tungstenite::tungstenite::Message::Binary(vec![
        1, 2, 3,
    ]))
    .await
    .unwrap();
    let reply = ws.next().await.unwrap().unwrap();
    let envelope: upap_proto::Envelope = serde_json::from_str(reply.to_text().unwrap()).unwrap();
    assert_eq!(envelope.payload["code"], "invalid_message");
}

#[tokio::test]
async fn replace_backend_emits_puppet_changed() {
    let port = 18995;
    let shared = SharedRuntime::new(Box::new(Live2dPuppet::demo()));
    let server = shared.clone();
    tokio::spawn(async move {
        let _ = upap::serve_shared(
            server,
            ServerConfig {
                host: "127.0.0.1".into(),
                port,
            },
        )
        .await;
    });
    tokio::time::sleep(std::time::Duration::from_millis(150)).await;

    let url = format!("ws://127.0.0.1:{port}/upap/v1");
    let mut client = Client::connect(&url, "swap-test", Source::Ai)
        .await
        .expect("connect");
    let ready = client.next_event().await.unwrap();
    assert_eq!(ready.payload["name"], "puppet.ready");
    let capabilities = shared.replace_backend(Box::new(VrmPuppet::demo())).await;
    assert_eq!(capabilities.puppet.backend, "vrm");
    let event = client.next_event().await.unwrap();
    assert_eq!(event.payload["name"], "puppet.changed");
    let refreshed = client.refresh_capabilities().await.unwrap();
    assert_eq!(refreshed.puppet.id, capabilities.puppet.id);
}
