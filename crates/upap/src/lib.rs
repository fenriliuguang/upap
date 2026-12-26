use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast, Mutex};
use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};
use tokio_tungstenite::tungstenite::Message;
use tracing::{info, warn};
use upap_proto::{Capabilities, Envelope, StateSnapshot, DEFAULT_HOST, DEFAULT_PORT, WS_PATH};
use upap_runtime::{PuppetBackend, Runtime};
use uuid::Uuid;

pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: DEFAULT_HOST.into(),
            port: DEFAULT_PORT,
        }
    }
}

#[derive(Clone)]
pub struct SharedRuntime {
    runtime: Arc<Mutex<Runtime>>,
    events: broadcast::Sender<String>,
}

impl SharedRuntime {
    pub fn new(backend: Box<dyn PuppetBackend>) -> Self {
        let (events, _) = broadcast::channel::<String>(64);
        Self {
            runtime: Arc::new(Mutex::new(Runtime::new(backend))),
            events,
        }
    }

    pub async fn native_snapshot(&self) -> BTreeMap<String, f32> {
        self.runtime.lock().await.native_snapshot()
    }

    pub async fn snapshot(&self) -> StateSnapshot {
        self.runtime.lock().await.snapshot()
    }

    pub async fn capabilities(&self) -> Capabilities {
        self.runtime.lock().await.capabilities().clone()
    }

    pub async fn replace_backend(&self, backend: Box<dyn PuppetBackend>) -> Capabilities {
        let (emitted, capabilities) = {
            let mut guard = self.runtime.lock().await;
            let emitted = guard.replace_backend(backend);
            (emitted, guard.capabilities().clone())
        };
        for event in emitted {
            let _ = self
                .events
                .send(serde_json::to_string(&event).unwrap_or_default());
        }
        capabilities
    }
}

pub async fn serve(backend: Box<dyn PuppetBackend>, config: ServerConfig) -> Result<()> {
    serve_shared(SharedRuntime::new(backend), config).await
}

pub async fn serve_shared(shared: SharedRuntime, config: ServerConfig) -> Result<()> {
    let listener = TcpListener::bind((config.host.as_str(), config.port))
        .await
        .with_context(|| format!("bind {}:{}", config.host, config.port))?;
    info!(
        "UPAP puppet listening on ws://{}:{}{}",
        config.host, config.port, WS_PATH
    );
    let runtime = shared.runtime;
    let events = shared.events;

    let tick_runtime = runtime.clone();
    let tick_events = events.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_millis(16));
        loop {
            interval.tick().await;
            let emitted = {
                let mut guard = tick_runtime.lock().await;
                guard.tick(16)
            };
            for event in emitted {
                let _ = tick_events.send(serde_json::to_string(&event).unwrap_or_default());
            }
        }
    });

    loop {
        let (stream, addr) = listener.accept().await?;
        info!("controller connected from {addr}");
        let runtime = runtime.clone();
        let events = events.clone();
        tokio::spawn(async move {
            if let Err(err) = handle_connection(stream, runtime, events).await {
                warn!("connection closed: {err:#}");
            }
        });
    }
}

async fn handle_connection(
    stream: TcpStream,
    runtime: Arc<Mutex<Runtime>>,
    events: broadcast::Sender<String>,
) -> Result<()> {
    let mut rx = events.subscribe();
    let ws = tokio_tungstenite::accept_hdr_async(stream, |req: &Request, res: Response| {
        if req.uri().path() == WS_PATH {
            Ok(res)
        } else {
            Err(
                tokio_tungstenite::tungstenite::handshake::server::ErrorResponse::new(Some(
                    "UPAP path must be /upap/v1".into(),
                )),
            )
        }
    })
    .await?;
    let (mut sink, mut source) = ws.split();
    let connection_id = Uuid::new_v4().to_string();

    loop {
        tokio::select! {
            incoming = source.next() => {
                let Some(incoming) = incoming else { break; };
                match incoming? {
                    Message::Text(text) => {
                        let replies = match serde_json::from_str::<Envelope>(&text) {
                            Ok(envelope) => {
                                let mut guard = runtime.lock().await;
                                guard.handle_on(&connection_id, envelope).replies
                            }
                            Err(err) => vec![Envelope::new(
                                "invalid",
                                "error",
                                serde_json::json!({
                                    "code": "invalid_message",
                                    "message": err.to_string(),
                                    "details": {}
                                }),
                            )],
                        };
                        for reply in replies {
                            sink.send(Message::Text(serde_json::to_string(&reply)?)).await?;
                        }
                    }
                    Message::Ping(payload) => sink.send(Message::Pong(payload)).await?,
                    Message::Close(_) => break,
                    Message::Binary(_) => {
                        let reply = Envelope::new(
                            "invalid",
                            "error",
                            serde_json::json!({
                                "code": "invalid_message",
                                "message": "binary frames are reserved in UPAP v1",
                                "details": {}
                            }),
                        );
                        sink.send(Message::Text(serde_json::to_string(&reply)?)).await?;
                    }
                    _ => {}
                }
            }
            event = rx.recv() => {
                if let Ok(event) = event {
                    sink.send(Message::Text(event)).await?;
                }
            }
        }
    }
    let events_out = {
        let mut guard = runtime.lock().await;
        guard.disconnect(&connection_id)
    };
    for event in events_out {
        let _ = events.send(serde_json::to_string(&event).unwrap_or_default());
    }
    Ok(())
}
