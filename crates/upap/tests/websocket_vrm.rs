use serde_json::json;
use upap::ServerConfig;
use upap_adapter_vrm::VrmPuppet;
use upap_proto::Source;
use upap_sdk::Client;

#[tokio::test]
async fn sdk_drives_vrm_over_websocket() {
    let port = 18992;
    tokio::spawn(async move {
        let _ = upap::serve(
            Box::new(VrmPuppet::demo()),
            ServerConfig {
                host: "127.0.0.1".into(),
                port,
            },
        )
        .await;
    });
    tokio::time::sleep(std::time::Duration::from_millis(150)).await;

    let url = format!("ws://127.0.0.1:{port}/upap/v1");
    let mut client = Client::connect(&url, "ws-vrm-test", Source::Ai)
        .await
        .expect("connect");
    assert_eq!(client.welcome.capabilities.puppet.backend, "vrm");

    client
        .request("action.play", json!({ "action": "nod" }))
        .await
        .unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    let state = client.state().await.unwrap();
    assert_eq!(state["action"], "nod");
    assert!(state["channels"]["head.pitch"].as_f64().unwrap() < -2.0);
}
