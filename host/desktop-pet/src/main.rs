use anyhow::{anyhow, Result};
use clap::{Parser, ValueEnum};
use minifb::{Key, Window, WindowOptions};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use upap::{serve_shared, ServerConfig, SharedRuntime};
use upap_adapter_live2d::{CubismSnapshot, Live2dPuppet};
use upap_adapter_vrm::VrmPuppet;
use upap_cubism::{resolve_core_path, CubismModel};
use upap_proto::Source;
use upap_render::{Frame, PuppetRenderer, ViewMode, DEFAULT_HEIGHT, DEFAULT_WIDTH};
use upap_runtime::PuppetBackend;
use upap_sdk::Client;

#[derive(Parser, Debug)]
#[command(name = "upap-pet", about = "Minimal UPAP desktop-pet host")]
struct Args {
    #[arg(long, value_enum, default_value_t = BackendKind::Live2d)]
    backend: BackendKind,
    #[arg(long, default_value_t = false)]
    linked_eyes: bool,
    #[arg(long, default_value_t = 18765)]
    port: u16,
    #[arg(long, default_value_t = 18766)]
    inspector_port: u16,
    #[arg(long, default_value_t = false)]
    demo: bool,
    #[arg(long, default_value_t = false)]
    serve_only: bool,
    #[arg(long, default_value_t = false)]
    window: bool,
    #[arg(long)]
    window_frames: Option<u32>,
    #[arg(long)]
    dump_frame: Option<PathBuf>,
    #[arg(long)]
    cubism_out: Option<PathBuf>,
    #[arg(long)]
    cubism_core: Option<PathBuf>,
    #[arg(long)]
    mapping: Option<std::path::PathBuf>,
    #[arg(long)]
    vrm: Option<std::path::PathBuf>,
    #[arg(long)]
    live2d: Option<std::path::PathBuf>,
    #[arg(long, default_value_t = false)]
    first_person: bool,
}

#[derive(Clone, Debug, ValueEnum)]
enum BackendKind {
    Live2d,
    Vrm,
}

impl BackendKind {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Live2d => "live2d",
            Self::Vrm => "vrm",
        }
    }
}

struct HostScene {
    renderer: PuppetRenderer,
    cubism: Option<CubismModel>,
}

impl HostScene {
    fn render(&mut self, backend: &str, native: &BTreeMap<String, f32>) -> Frame {
        if let Some(model) = self.cubism.as_mut() {
            if model.apply_native(native).is_ok() {
                if let Ok(meshes) = model.draw_meshes() {
                    return self
                        .renderer
                        .render_meshes(&meshes, DEFAULT_WIDTH, DEFAULT_HEIGHT);
                }
            }
        }
        self.renderer
            .render(backend, native, DEFAULT_WIDTH, DEFAULT_HEIGHT)
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                tracing_subscriber::EnvFilter::new("info,wgpu_hal=warn,wgpu_core=warn,naga=warn")
            }),
        )
        .init();
    let args = Args::parse();
    let backend = make_backend(
        args.backend.clone(),
        args.linked_eyes,
        args.mapping.as_deref(),
        args.vrm.as_deref(),
        args.live2d.as_deref(),
    )?;
    let puppet_id = backend.capabilities().puppet.id.clone();
    let shared = SharedRuntime::new(backend);
    let mut scene = make_scene(
        args.backend.as_str(),
        args.vrm.as_deref(),
        args.live2d.as_deref(),
        args.cubism_core.as_deref(),
        args.first_person,
    );
    println!("renderer={}", scene.renderer.kind().as_str());
    if scene.cubism.is_some() {
        println!("cubism=loaded");
    }

    let server_runtime = shared.clone();
    let port = args.port;
    tokio::spawn(async move {
        if let Err(err) = serve_shared(
            server_runtime,
            ServerConfig {
                host: "127.0.0.1".into(),
                port,
            },
        )
        .await
        {
            tracing::error!("puppet server failed: {err:#}");
        }
    });

    let latest_png = Arc::new(Mutex::new(Vec::<u8>::new()));
    let inspector_port = args.inspector_port;
    let protocol_port = args.port;
    let inspector_png = latest_png.clone();
    let inspector_runtime = shared.clone();
    let current_backend = Arc::new(Mutex::new(args.backend.clone()));
    let inspector_backend = current_backend.clone();
    tokio::spawn(async move {
        if let Err(err) = serve_inspector(
            inspector_port,
            protocol_port,
            inspector_png,
            inspector_runtime,
            inspector_backend,
        )
        .await
        {
            tracing::error!("inspector failed: {err:#}");
        }
    });

    tokio::time::sleep(std::time::Duration::from_millis(150)).await;
    println!("puppet={puppet_id}");
    println!("protocol=ws://127.0.0.1:{}/upap/v1", args.port);
    println!("inspector=http://127.0.0.1:{}/", args.inspector_port);

    if args.demo {
        run_demo(args.port).await?;
    }

    if let Some(path) = &args.dump_frame {
        dump_current_frame(&shared, &mut scene, args.backend.as_str(), path).await?;
        println!("dumped={}", path.display());
    }

    if let Some(path) = &args.cubism_out {
        if !args.window && args.window_frames.is_none() && !args.serve_only {
            let native = shared.native_snapshot().await;
            CubismSnapshot::from_native(&native)
                .write_path(path)
                .map_err(|err| anyhow!(err))?;
            println!("cubism={}", path.display());
        }
    }

    if args.window || args.window_frames.is_some() {
        run_native_window(
            shared,
            scene,
            current_backend,
            args.cubism_out.clone(),
            args.window_frames,
            latest_png,
        )
        .await?;
        return Ok(());
    }

    if args.serve_only {
        if let Some(path) = args.cubism_out.clone() {
            let cubism_runtime = shared.clone();
            tokio::spawn(async move {
                loop {
                    let native = cubism_runtime.native_snapshot().await;
                    if let Err(err) = CubismSnapshot::from_native(&native).write_path(&path) {
                        tracing::error!("cubism snapshot failed: {err}");
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                }
            });
        }
        spawn_frame_loop(shared.clone(), scene, current_backend.clone(), latest_png).await;
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(3600)).await;
        }
    }

    if !args.demo && args.dump_frame.is_none() {
        run_demo(args.port).await?;
    }
    Ok(())
}

fn make_backend(
    kind: BackendKind,
    linked_eyes: bool,
    mapping: Option<&std::path::Path>,
    vrm: Option<&std::path::Path>,
    live2d: Option<&std::path::Path>,
) -> Result<Box<dyn PuppetBackend>> {
    match kind {
        BackendKind::Live2d => {
            let mapping = match mapping {
                Some(path) => {
                    upap_adapter_live2d::Mapping::from_path(path).map_err(anyhow::Error::msg)?
                }
                None => upap_adapter_live2d::default_mapping(),
            };
            if let Some(path) = live2d {
                Ok(Box::new(
                    Live2dPuppet::from_model_path(path, mapping).map_err(anyhow::Error::msg)?,
                ))
            } else {
                Ok(Box::new(Live2dPuppet::new(!linked_eyes, mapping)))
            }
        }
        BackendKind::Vrm => {
            let mapping = match mapping {
                Some(path) => {
                    upap_adapter_vrm::Mapping::from_path(path).map_err(anyhow::Error::msg)?
                }
                None => upap_adapter_vrm::default_mapping(),
            };
            if let Some(path) = vrm {
                Ok(Box::new(
                    VrmPuppet::from_model_path(path, mapping).map_err(anyhow::Error::msg)?,
                ))
            } else {
                Ok(Box::new(VrmPuppet::new(!linked_eyes, mapping)))
            }
        }
    }
}

fn make_scene(
    backend: &str,
    vrm: Option<&Path>,
    live2d: Option<&Path>,
    cubism_core: Option<&Path>,
    first_person: bool,
) -> HostScene {
    if backend == "vrm" {
        if let Some(path) = vrm {
            match PuppetRenderer::from_model_path(path) {
                Ok(mut renderer) => {
                    if first_person {
                        renderer.set_view(ViewMode::FirstPerson);
                    }
                    return HostScene {
                        renderer,
                        cubism: None,
                    };
                }
                Err(err) => {
                    tracing::warn!("textured VRM load failed, using software face: {err}");
                }
            }
        }
    }
    if backend == "live2d" {
        if let Some(model_path) = live2d {
            let model_dir = if model_path.is_dir() {
                Some(model_path)
            } else {
                model_path.parent()
            };
            if let Some(core_path) = resolve_core_path(cubism_core, model_dir) {
                match CubismModel::load(&core_path, model_path) {
                    Ok(model) => {
                        println!("cubism-core={}", core_path.display());
                        return HostScene {
                            renderer: PuppetRenderer::from_textures(model.textures().to_vec()),
                            cubism: Some(model),
                        };
                    }
                    Err(err) => {
                        tracing::warn!("Cubism runtime load failed, using software face: {err}");
                    }
                }
            } else {
                tracing::info!(
                    "Cubism Core was not supplied; Live2D stays on the parameter surface and software face"
                );
            }
        }
    }
    HostScene {
        renderer: PuppetRenderer::software(),
        cubism: None,
    }
}

async fn dump_current_frame(
    shared: &SharedRuntime,
    scene: &mut HostScene,
    backend: &str,
    path: &Path,
) -> Result<()> {
    let native = shared.native_snapshot().await;
    scene
        .render(backend, &native)
        .write_ppm(path)
        .map_err(|err| anyhow!(err))
}

fn publish_png(latest_png: &Arc<Mutex<Vec<u8>>>, frame: &Frame) {
    if let Ok(png) = frame.encode_png() {
        if let Ok(mut slot) = latest_png.lock() {
            *slot = png;
        }
    }
}

async fn spawn_frame_loop(
    shared: SharedRuntime,
    mut scene: HostScene,
    backend: Arc<Mutex<BackendKind>>,
    latest_png: Arc<Mutex<Vec<u8>>>,
) {
    let latest = Arc::new(Mutex::new(shared.native_snapshot().await));
    let latest_tick = latest.clone();
    tokio::spawn(async move {
        loop {
            let native = shared.native_snapshot().await;
            if let Ok(mut slot) = latest_tick.lock() {
                *slot = native;
            }
            tokio::time::sleep(std::time::Duration::from_millis(16)).await;
        }
    });
    tokio::task::spawn_blocking(move || loop {
        let native = latest
            .lock()
            .map(|slot| slot.clone())
            .unwrap_or_else(|_| BTreeMap::new());
        let backend_name = backend
            .lock()
            .map(|kind| kind.as_str().to_string())
            .unwrap_or_else(|_| "live2d".into());
        let frame = scene.render(&backend_name, &native);
        publish_png(&latest_png, &frame);
        std::thread::sleep(std::time::Duration::from_millis(16));
    });
}

async fn run_native_window(
    shared: SharedRuntime,
    mut scene: HostScene,
    backend: Arc<Mutex<BackendKind>>,
    cubism_out: Option<PathBuf>,
    max_frames: Option<u32>,
    latest_png: Arc<Mutex<Vec<u8>>>,
) -> Result<()> {
    let latest = Arc::new(Mutex::new(shared.native_snapshot().await));
    let latest_tick = latest.clone();
    let shared_tick = shared.clone();
    tokio::spawn(async move {
        loop {
            let native = shared_tick.native_snapshot().await;
            if let Ok(mut slot) = latest_tick.lock() {
                *slot = native;
            }
            tokio::time::sleep(std::time::Duration::from_millis(16)).await;
        }
    });

    tokio::task::spawn_blocking(move || {
        let mut window = Window::new(
            "UPAP desktop pet",
            DEFAULT_WIDTH as usize,
            DEFAULT_HEIGHT as usize,
            WindowOptions::default(),
        )
        .map_err(|err| anyhow!("native window failed: {err}"))?;
        window.set_target_fps(60);
        let mut frames = 0u32;
        while window.is_open() && !window.is_key_down(Key::Escape) {
            let native = latest
                .lock()
                .map(|slot| slot.clone())
                .unwrap_or_else(|_| BTreeMap::new());
            if let Some(path) = &cubism_out {
                let _ = CubismSnapshot::from_native(&native).write_path(path);
            }
            let backend_name = backend
                .lock()
                .map(|kind| kind.as_str().to_string())
                .unwrap_or_else(|_| "live2d".into());
            let frame = scene.render(&backend_name, &native);
            publish_png(&latest_png, &frame);
            window
                .update_with_buffer(&frame.pixels, frame.width as usize, frame.height as usize)
                .map_err(|err| anyhow!("native window update failed: {err}"))?;
            frames = frames.saturating_add(1);
            if max_frames.is_some_and(|limit| frames >= limit) {
                break;
            }
        }
        Ok(())
    })
    .await
    .map_err(|err| anyhow!("native window thread failed: {err}"))?
}

async fn run_demo(port: u16) -> Result<()> {
    let url = format!("ws://127.0.0.1:{port}/upap/v1");
    let mut client = Client::connect(&url, "desktop-pet", Source::Ai).await?;
    println!(
        "connected backend={} actions={}",
        client.welcome.capabilities.puppet.backend,
        client.welcome.capabilities.actions.len()
    );

    client
        .request("speech.set", json!({ "state": "listening" }))
        .await?;
    client
        .request(
            "speech.set",
            json!({ "state": "speaking", "mouthOpen": 0.65, "mouthForm": 0.4 }),
        )
        .await?;
    client
        .request("action.play", json!({ "action": "expression.happy" }))
        .await?;
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    client
        .request("action.play", json!({ "action": "nod", "interrupt": true }))
        .await?;
    tokio::time::sleep(std::time::Duration::from_millis(350)).await;
    client
        .request(
            "track.submit",
            json!({
                "trackId": "wink-tilt",
                "keys": [
                    { "tMs": 0, "channel": "eye.left.open", "value": 1.0 },
                    { "tMs": 120, "channel": "eye.left.open", "value": 0.0, "ease": "easeInOut" },
                    { "tMs": 240, "channel": "eye.left.open", "value": 1.0, "ease": "easeInOut" },
                    { "tMs": 0, "channel": "head.roll", "value": 0.0 },
                    { "tMs": 200, "channel": "head.roll", "value": 8.0, "ease": "easeOut" },
                    { "tMs": 500, "channel": "head.roll", "value": 0.0, "ease": "easeInOut" }
                ]
            }),
        )
        .await?;
    tokio::time::sleep(std::time::Duration::from_millis(220)).await;
    let mid = client.state().await?;
    println!("derived-state={mid}");
    client
        .request("interrupt", json!({ "scope": "all" }))
        .await?;
    let end = client.state().await?;
    println!("after-interrupt={end}");
    if end["speech"] != "idle" {
        return Err(anyhow!("interrupt did not reset speech"));
    }
    Ok(())
}

async fn serve_inspector(
    port: u16,
    protocol_port: u16,
    latest_png: Arc<Mutex<Vec<u8>>>,
    shared: SharedRuntime,
    current_backend: Arc<Mutex<BackendKind>>,
) -> Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port)).await?;
    let html =
        include_str!("../web/index.html").replace("__UPAP_PORT__", &protocol_port.to_string());
    loop {
        let (mut stream, _) = listener.accept().await?;
        let html = html.clone();
        let latest_png = latest_png.clone();
        let shared = shared.clone();
        let current_backend = current_backend.clone();
        tokio::spawn(async move {
            let mut buf = vec![0u8; 2048];
            let n = stream.read(&mut buf).await.unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..n]);
            let method = request.split_whitespace().next().unwrap_or("GET");
            let path = request.split_whitespace().nth(1).unwrap_or("/");
            if method == "POST" && path.starts_with("/swap") {
                let next = {
                    let mut kind = current_backend
                        .lock()
                        .unwrap_or_else(|err| err.into_inner());
                    *kind = match *kind {
                        BackendKind::Live2d => BackendKind::Vrm,
                        BackendKind::Vrm => BackendKind::Live2d,
                    };
                    kind.clone()
                };
                match make_backend(next.clone(), false, None, None, None) {
                    Ok(backend) => {
                        let capabilities = shared.replace_backend(backend).await;
                        let body =
                            serde_json::to_vec(&capabilities).unwrap_or_else(|_| b"{}".to_vec());
                        let header = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            body.len()
                        );
                        let _ = stream.write_all(header.as_bytes()).await;
                        let _ = stream.write_all(&body).await;
                    }
                    Err(err) => {
                        let body = format!("{err:#}");
                        let response = format!(
                            "HTTP/1.1 500 Internal Server Error\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            body.len()
                        );
                        let _ = stream.write_all(response.as_bytes()).await;
                        let _ = stream.write_all(body.as_bytes()).await;
                    }
                }
                return;
            }
            if path.starts_with("/frame.png") {
                let body = latest_png
                    .lock()
                    .map(|slot| slot.clone())
                    .unwrap_or_default();
                if body.is_empty() {
                    let response = "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
                    let _ = stream.write_all(response.as_bytes()).await;
                    return;
                }
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(header.as_bytes()).await;
                let _ = stream.write_all(&body).await;
                return;
            }
            let body = html.as_bytes();
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes()).await;
            let _ = stream.write_all(body).await;
        });
    }
}
