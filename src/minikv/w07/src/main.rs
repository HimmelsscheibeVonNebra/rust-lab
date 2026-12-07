// minikv 0.7 -- 오류가 나도 죽지 않는 명령 루프
use std::io::{self, Write};

use minikv::{parse, Command, KvError, Store};

/// 명령 하나를 실행한다. 계속할지(true) 끝낼지(false)를 돌려준다.
fn execute(store: &mut Store, command: Command) -> Result<bool, KvError> {
    match command {
        Command::Set { key, value } => {
            store.set(key, value);
            println!("OK");
        }
        Command::Get(key) => println!("{}", store.get(&key).unwrap_or("(nil)")),
        Command::Del(key) => println!("{}", if store.remove(&key).is_some() { 1 } else { 0 }),
        Command::Keys => println!("{}", store.keys().join(" ")),
        Command::Save(path) => println!("saved {} entries", store.save(&path)?),
        Command::Load(path) => println!("loaded {} entries", store.load(&path)?),
        Command::Help => println!("commands: set get del keys save load help quit"),
        Command::Quit => return Ok(false),
    }
    Ok(true)
}

fn main() {
    println!("minikv {}", minikv::VERSION);
    let mut store = Store::new();
    loop {
        print!("> ");
        io::stdout().flush().expect("flush failed");
        let mut line = String::new();
        if io::stdin().read_line(&mut line).expect("read failed") == 0 {
            break;
        }
        // 파싱과 실행을 and_then 으로 잇는다: 어느 쪽에서 실패해도 Err 하나로 모인다
        match parse(&line).and_then(|command| execute(&mut store, command)) {
            Ok(true) => {}
            Ok(false) => break,
            Err(KvError::Empty) => {}
            Err(e) => println!("error: {e}"),
        }
    }
    println!("{} entries", store.len());
}
