//! 14주차: tokio 비동기 서버.
use std::sync::{Arc, Mutex};
use std::time::Duration;

use minikv::{Engine, MemStore, Reply};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast;
use tokio::time::timeout;

type Shared = Arc<Mutex<Engine>>;

fn slow_hash(text: String) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for _ in 0..20_000_000 {
        for b in text.bytes() {
            h = (h ^ b as u64).wrapping_mul(1099511628211);
        }
    }
    h
}

async fn handle(
    socket: TcpStream,
    engine: Shared,
    events: broadcast::Sender<String>,
    idle: Duration,
) -> std::io::Result<()> {
    let (reader, mut writer) = socket.into_split();
    let mut lines = BufReader::new(reader).lines();
    loop {
        let line = match timeout(idle, lines.next_line()).await {
            Err(_) => {
                writer.write_all(b"timeout\n").await?;
                break;
            }
            Ok(line) => match line? {
                Some(line) => line,
                None => break,
            },
        };
        if line.trim() == "subscribe" {
            let mut rx = events.subscribe();
            writer.write_all(b"subscribed\n").await?;
            while let Ok(event) = rx.recv().await {
                writer.write_all(format!("{event}\n").as_bytes()).await?;
            }
            break;
        }
        if let Some(text) = line.trim().strip_prefix("hash-blocking ") {
            let h = slow_hash(text.to_string()); // 런타임 스레드를 막는다
            writer.write_all(format!("{h}\n").as_bytes()).await?;
            continue;
        }
        if let Some(text) = line.trim().strip_prefix("hash ") {
            let text = text.to_string();
            let h = tokio::task::spawn_blocking(move || slow_hash(text)).await.unwrap();
            writer.write_all(format!("{h}\n").as_bytes()).await?;
            continue;
        }
        // 잠금 가드는 .await 전에 놓는다.
        let reply = {
            let mut engine = engine.lock().unwrap();
            engine.run_line(&line)
        };
        let text = match reply {
            Ok(Reply::Bye) => {
                writer.write_all(b"bye\n").await?;
                break;
            }
            Ok(reply) => {
                if line.trim_start().starts_with("set ") {
                    let _ = events.send(format!("changed: {}", line.trim()));
                }
                format!("{reply}\n")
            }
            Err(e) => format!("ERR {e}\n"),
        };
        writer.write_all(text.as_bytes()).await?;
    }
    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::io::Result<()> {
    let addr = std::env::args().nth(1).unwrap_or_else(|| "127.0.0.1:7879".to_string());
    let idle_secs: u64 = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(30);
    let listener = TcpListener::bind(&addr).await?;
    let engine: Shared = Arc::new(Mutex::new(Engine::new(Box::new(MemStore::default()))));
    let (events, _) = broadcast::channel::<String>(64);
    eprintln!("async server on {addr}");
    loop {
        tokio::select! {
            accepted = listener.accept() => {
                let (socket, _) = accepted?;
                let engine = Arc::clone(&engine);
                let events = events.clone();
                tokio::spawn(async move {
                    if let Err(e) = handle(socket, engine, events, Duration::from_secs(idle_secs)).await {
                        eprintln!("client error: {e}");
                    }
                });
            }
            _ = tokio::signal::ctrl_c() => {
                eprintln!("shutting down");
                break;
            }
        }
    }
    Ok(())
}
