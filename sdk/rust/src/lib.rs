use anyhow::{anyhow, Context, Result};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::net::TcpStream;
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};
use upap_proto::{Envelope, Source, Welcome, DEFAULT_HOST, DEFAULT_PORT, WS_PATH};
use uuid::Uuid;

pub struct Client {
    ws: WebSocketStream<MaybeTlsStream<TcpStream>>,
    pub welcome: Welcome,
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
                if envelope.ty == "error" {
                    return Err(anyhow!("hello failed: {}", envelope.payload));
                }
            }
        };
        Ok(Self { ws, welcome })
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
                    continue;
                }
                if reply.id == envelope.id || reply.ty == "error" {
                    return Ok(reply);
                }
            }
        }
    }

    pub async fn state(&mut self) -> Result<Value> {
        let reply = self.request("state.get", json!({})).await?;
        if reply.ty == "error" {
            return Err(anyhow!("{}", reply.payload));
        }
        Ok(reply.payload)
    }

    pub async fn close(&mut self) -> Result<()> {
        let _ = self.request("bye", json!({})).await;
        self.ws.close(None).await.context("close websocket")?;
        Ok(())
    }
}
