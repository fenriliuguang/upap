use anyhow::{anyhow, Result};
use clap::Parser;
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use upap_proto::Source;
use upap_sdk::Client;

#[derive(Parser, Debug)]
#[command(name = "upap-debug", about = "Interactive UPAP v1 controller debugger")]
struct Args {
    #[arg(long, default_value = "ws://127.0.0.1:18765/upap/v1")]
    url: String,
    #[arg(long, default_value = "debugger")]
    name: String,
    #[arg(long, default_value = "manual")]
    source: String,
    #[arg(long, default_value_t = false)]
    demo: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();
    let args = Args::parse();
    let source = parse_source(&args.source)?;
    let mut client = Client::connect(&args.url, &args.name, source).await?;
    println!(
        "connected puppet={} backend={}",
        client.welcome.puppet_id, client.welcome.capabilities.puppet.backend
    );
    println!(
        "tools={}",
        serde_json::to_string_pretty(&upap_sdk::capability_tools(&client.welcome.capabilities))?
    );

    if args.demo {
        return run_demo(&mut client).await;
    }

    println!("commands: caps | state | play <action> | stop | set <channel> <value> | stream <channel> <value> [seq] [clockMs] | speak <state> [mouth] | flags <json> | interrupt [scope] | tools | events | bye");
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    loop {
        print!("upap> ");
        stdout.flush()?;
        let mut line = String::new();
        if stdin.lock().read_line(&mut line)? == 0 {
            break;
        }
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if matches!(line, "bye" | "quit" | "exit") {
            client.close().await?;
            break;
        }
        match handle_command(&mut client, line).await {
            Ok(text) => println!("{text}"),
            Err(err) => eprintln!("error: {err:#}"),
        }
        for event in client.drain_events() {
            println!("event {}", event.payload);
            if event.payload["name"] == "puppet.changed" {
                match client.refresh_capabilities().await {
                    Ok(capabilities) => {
                        println!(
                            "puppet-changed id={} backend={}",
                            capabilities.puppet.id, capabilities.puppet.backend
                        );
                    }
                    Err(err) => eprintln!("error: refresh capabilities failed: {err:#}"),
                }
            }
        }
    }
    Ok(())
}

async fn run_demo(client: &mut Client) -> Result<()> {
    client.speak("speaking", Some(0.6), Some(0.3)).await?;
    client.play("nod", true).await?;
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    let state = client.state().await?;
    println!("demo-state={state}");
    client.interrupt("all").await?;
    client.close().await?;
    Ok(())
}

async fn handle_command(client: &mut Client, line: &str) -> Result<String> {
    let mut parts = line.split_whitespace();
    let cmd = parts.next().unwrap_or("");
    match cmd {
        "caps" => Ok(serde_json::to_string_pretty(&client.welcome.capabilities)?),
        "tools" => Ok(serde_json::to_string_pretty(&upap_sdk::capability_tools(
            &client.welcome.capabilities,
        ))?),
        "state" => Ok(serde_json::to_string_pretty(&client.state().await?)?),
        "events" => Ok(serde_json::to_string_pretty(&client.drain_events())?),
        "play" => {
            let action = parts
                .next()
                .ok_or_else(|| anyhow!("play needs an action"))?;
            let reply = client.play(action, true).await?;
            Ok(reply.payload.to_string())
        }
        "stop" => {
            let reply = client.stop(parts.next()).await?;
            Ok(reply.payload.to_string())
        }
        "set" => {
            let channel = parts.next().ok_or_else(|| anyhow!("set needs a channel"))?;
            let value: f32 = parts
                .next()
                .ok_or_else(|| anyhow!("set needs a value"))?
                .parse()?;
            let reply = client.set_channels(json!({ channel: value })).await?;
            Ok(reply.payload.to_string())
        }
        "stream" => {
            let channel = parts
                .next()
                .ok_or_else(|| anyhow!("stream needs a channel"))?;
            let value: f32 = parts
                .next()
                .ok_or_else(|| anyhow!("stream needs a value"))?
                .parse()?;
            let seq = parts.next().map(|item| item.parse::<u64>()).transpose()?;
            let clock_ms = parts.next().map(|item| item.parse::<u64>()).transpose()?;
            let reply = client
                .stream_sample(json!({ channel: value }), seq, clock_ms)
                .await?;
            Ok(reply.payload.to_string())
        }
        "speak" => {
            let state = parts.next().unwrap_or("speaking");
            let mouth = parts.next().map(|item| item.parse::<f32>()).transpose()?;
            let reply = client.speak(state, mouth, None).await?;
            Ok(reply.payload.to_string())
        }
        "flags" => {
            let payload: Value = serde_json::from_str(line["flags".len()..].trim())?;
            let reply = client.speak_flags(payload).await?;
            Ok(reply.payload.to_string())
        }
        "interrupt" => {
            let scope = parts.next().unwrap_or("all");
            let reply = client.interrupt(scope).await?;
            Ok(reply.payload.to_string())
        }
        other => {
            let payload: Value = if line.len() > other.len() {
                serde_json::from_str(line[other.len()..].trim()).unwrap_or(json!({}))
            } else {
                json!({})
            };
            let reply = client.request(other, payload).await?;
            Ok(reply.payload.to_string())
        }
    }
}

fn parse_source(value: &str) -> Result<Source> {
    match value {
        "manual" => Ok(Source::Manual),
        "ai" => Ok(Source::Ai),
        "tracking" => Ok(Source::Tracking),
        other => Err(anyhow!("unknown source {other}")),
    }
}
