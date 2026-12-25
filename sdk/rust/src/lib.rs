use anyhow::{anyhow, Context, Result};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::net::TcpStream;
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};
use upap_proto::{Envelope, Source, Welcome, DEFAULT_HOST, DEFAULT_PORT, WS_PATH};
use uuid::Uuid;

mod tools;

pub use tools::capability_tools;

pub struct Client {
    ws: WebSocketStream<MaybeTlsStream<TcpStream>>,
    pub welcome: Welcome,
    events: Vec<Envelope>,
}

impl Client {
    pub async fn connect(url: &str, name: &str, source: Source) -> Result<Self> {
        let (mut ws, _) = connect_async(url)
            .await
            .with_context(|| format!("connect {url}"))?;
        let hello = Envelope::new(
            Uuid::new_v4().to_string(),
            "hello",
            json!({
                "role": "controller",
                "protocol": "upap",
                "version": "1.0",
                "name": name,
                "source": source,
            }),
        );
        ws.send(tokio_tungstenite::tungstenite::Message::Text(
            serde_json::to_string(&hello)?,
        ))
        .await?;
        let mut events = Vec::new();
        let welcome = loop {
            let msg = ws
                .next()
                .await
                .ok_or_else(|| anyhow!("server closed before welcome"))??;
            if let tokio_tungstenite::tungstenite::Message::Text(text) = msg {
                let envelope: Envelope = serde_json::from_str(&text)?;
                if envelope.ty == "welcome" {
                    break envelope.parse_payload::<Welcome>()?;
                }
                if envelope.ty == "event" {
                    events.push(envelope);
                    continue;
                }
                if envelope.ty == "error" {
                    return Err(anyhow!("hello failed: {}", envelope.payload));
                }
            }
        };
        Ok(Self {
            ws,
            welcome,
            events,
        })
    }

    pub async fn connect_local(name: &str, source: Source) -> Result<Self> {
        let url = format!("ws://{DEFAULT_HOST}:{DEFAULT_PORT}{WS_PATH}");
        Self::connect(&url, name, source).await
    }

    pub async fn request(&mut self, ty: &str, payload: Value) -> Result<Envelope> {
        let envelope = Envelope::new(Uuid::new_v4().to_string(), ty, payload);
        self.ws
            .send(tokio_tungstenite::tungstenite::Message::Text(
                serde_json::to_string(&envelope)?,
            ))
            .await?;
        loop {
            let msg = self
                .ws
                .next()
                .await
                .ok_or_else(|| anyhow!("server closed"))??;
            if let tokio_tungstenite::tungstenite::Message::Text(text) = msg {
                let reply: Envelope = serde_json::from_str(&text)?;
                if reply.ty == "event" {
                    self.events.push(reply);
                    continue;
                }
                if reply.id == envelope.id || reply.ty == "error" {
                    return Ok(reply);
                }
            }
        }
    }

    pub async fn play(&mut self, action: &str, interrupt: bool) -> Result<Envelope> {
        self.request(
            "action.play",
            json!({ "action": action, "interrupt": interrupt }),
        )
        .await
    }

    pub async fn stop(&mut self, action: Option<&str>) -> Result<Envelope> {
        let payload = match action {
            Some(action) => json!({ "action": action }),
            None => json!({}),
        };
        self.request("action.stop", payload).await
    }

    pub async fn set_channels(&mut self, values: Value) -> Result<Envelope> {
        self.request("channel.set", json!({ "values": values }))
            .await
    }

    pub async fn stream_channels(&mut self, values: Value) -> Result<Envelope> {
        self.request("channel.stream", json!({ "values": values }))
            .await
    }

    pub async fn speak(
        &mut self,
        state: &str,
        mouth_open: Option<f32>,
        mouth_form: Option<f32>,
    ) -> Result<Envelope> {
        let mut payload = json!({ "state": state });
        if let Some(mouth_open) = mouth_open {
            payload["mouthOpen"] = json!(mouth_open);
        }
        if let Some(mouth_form) = mouth_form {
            payload["mouthForm"] = json!(mouth_form);
        }
        self.request("speech.set", payload).await
    }

    pub async fn interrupt(&mut self, scope: &str) -> Result<Envelope> {
        self.request("interrupt", json!({ "scope": scope })).await
    }

    pub async fn state(&mut self) -> Result<Value> {
        let reply = self.request("state.get", json!({})).await?;
        if reply.ty == "error" {
            return Err(anyhow!("{}", reply.payload));
        }
        Ok(reply.payload)
    }

    pub fn drain_events(&mut self) -> Vec<Envelope> {
        std::mem::take(&mut self.events)
    }

    pub async fn next_event(&mut self) -> Result<Envelope> {
        if let Some(event) = self.events.first().cloned() {
            self.events.remove(0);
            return Ok(event);
        }
        loop {
            let msg = self
                .ws
                .next()
                .await
                .ok_or_else(|| anyhow!("server closed"))??;
            if let tokio_tungstenite::tungstenite::Message::Text(text) = msg {
                let reply: Envelope = serde_json::from_str(&text)?;
                if reply.ty == "event" {
                    return Ok(reply);
                }
            }
        }
    }

    pub async fn close(&mut self) -> Result<()> {
        let _ = self.request("bye", json!({})).await;
        self.ws.close(None).await.context("close websocket")?;
        Ok(())
    }
}
