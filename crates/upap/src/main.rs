use anyhow::Result;
use clap::{Parser, ValueEnum};
use upap::{serve, ServerConfig};
use upap_adapter_live2d::Live2dPuppet;
use upap_adapter_vrm::VrmPuppet;
use upap_runtime::FakePuppet;

#[derive(Parser, Debug)]
#[command(name = "upap-server", about = "UPAP v1 local puppet server")]
struct Args {
    #[arg(long, default_value = "127.0.0.1")]
    host: String,
    #[arg(long, default_value_t = 18765)]
    port: u16,
    #[arg(long, value_enum, default_value_t = BackendKind::Live2d)]
    backend: BackendKind,
    #[arg(long, default_value_t = false)]
    linked_eyes: bool,
}

#[derive(Clone, Debug, ValueEnum)]
enum BackendKind {
    Fake,
    Live2d,
    Vrm,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();
    let args = Args::parse();
    let backend: Box<dyn upap_runtime::PuppetBackend> = match (args.backend, args.linked_eyes) {
        (BackendKind::Fake, false) => Box::new(FakePuppet::full()),
        (BackendKind::Fake, true) => Box::new(FakePuppet::linked_eyes()),
        (BackendKind::Live2d, false) => Box::new(Live2dPuppet::demo()),
        (BackendKind::Live2d, true) => Box::new(Live2dPuppet::linked_eyes()),
        (BackendKind::Vrm, false) => Box::new(VrmPuppet::demo()),
        (BackendKind::Vrm, true) => Box::new(VrmPuppet::linked_eyes()),
    };
    serve(
        backend,
        ServerConfig {
            host: args.host,
            port: args.port,
        },
    )
    .await
}
