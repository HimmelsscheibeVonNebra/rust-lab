use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use minikv::{Engine, FileStore, KvError, MemStore, Reply, Storage};

/// 작은 키-값 저장소
#[derive(Parser)]
#[command(name = "minikv", version)]
struct Cli {
    /// 저장 엔진: mem 또는 file
    #[arg(long, default_value = "mem")]
    engine: String,
    /// file 엔진이 쓰는 로그 파일
    #[arg(long, default_value = "minikv.log")]
    file: PathBuf,
    /// 한 번 실행할 명령 (없으면 대화형)
    command: Vec<String>,
}

fn open_store(cli: &Cli) -> Result<Box<dyn Storage>, KvError> {
    // 두 갈래의 타입이 다르지만 Box<dyn Storage> 하나로 모인다 (12주차).
    let store: Box<dyn Storage> = match cli.engine.as_str() {
        "file" => Box::new(FileStore::open(&cli.file)?),
        _ => Box::new(MemStore::default()),
    };
    Ok(store)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let mut engine = match open_store(&cli) {
        Ok(store) => Engine::new(store),
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };

    if !cli.command.is_empty() {
        return match engine.run_line(&cli.command.join(" ")) {
            Ok(reply) => {
                println!("{reply}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        };
    }

    let stdin = io::stdin();
    loop {
        print!("> ");
        io::stdout().flush().expect("stdout flush");
        let mut line = String::new();
        if stdin.lock().read_line(&mut line).expect("stdin read") == 0 {
            break;
        }
        if line.trim().is_empty() {
            continue;
        }
        match engine.run_line(&line) {
            Ok(Reply::Bye) => break,
            Ok(reply) => println!("{reply}"),
            Err(e) => println!("error: {e}"),
        }
    }
    ExitCode::SUCCESS
}
