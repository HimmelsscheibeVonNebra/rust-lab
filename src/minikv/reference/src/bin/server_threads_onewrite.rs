//! 13주차: 스레드 풀 서버.
use std::io::{self, BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

use minikv::pool::ThreadPool;
use minikv::{Engine, MemStore, Reply};

fn handle(stream: TcpStream, engine: Arc<Mutex<Engine>>) -> io::Result<()> {
    let reader = BufReader::new(stream.try_clone()?);
    let mut writer = stream;
    for line in reader.lines() {
        let line = line?;
        // 잠금은 이 블록 안에서만 쥔다.
        let reply = {
            let mut engine = engine.lock().unwrap();
            engine.run_line(&line)
        };
        match reply {
            Ok(Reply::Bye) => {
                writeln!(writer, "bye")?;
                break;
            }
            Ok(reply) => writer.write_all(format!("{reply}\n").as_bytes())?,
            Err(e) => writer.write_all(format!("ERR {e}\n").as_bytes())?,
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let addr = std::env::args().nth(1).unwrap_or_else(|| "127.0.0.1:7878".to_string());
    let workers: usize = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(4);
    let engine = Arc::new(Mutex::new(Engine::new(Box::new(MemStore::default()))));
    let listener = TcpListener::bind(&addr)?;
    let pool = ThreadPool::new(workers);
    eprintln!("listening on {addr} with {workers} workers");
    for (id, stream) in listener.incoming().enumerate() {
        let stream = stream?;
        let engine = Arc::clone(&engine);
        pool.execute(move || {
            if let Err(e) = handle(stream, engine) {
                eprintln!("client {id}: {e}");
            }
        });
    }
    Ok(())
}
