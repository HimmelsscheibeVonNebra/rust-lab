// 6주차 2.1 -- 바이너리 크레이트: 입출력만 맡고, 일은 라이브러리(minikv)가 한다.
use std::io::{self, Write};

use minikv::{parse, Command, Store};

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
        match parse(&line) {
            Command::Set { key, value } => {
                store.set(key, value);
                println!("OK");
            }
            Command::Get(key) => println!("{}", store.get(&key).unwrap_or("(nil)")),
            Command::Del(key) => println!("{}", if store.remove(&key).is_some() { 1 } else { 0 }),
            Command::Strlen(key) => println!("{}", store.strlen(&key).unwrap_or(0)),
            Command::Keys => println!("{}", store.keys().join(" ")),
            Command::Help => println!("commands: set get del strlen keys help quit"),
            Command::Quit => break,
            Command::Unknown(what) => println!("unknown command: {what}"),
        }
    }
    println!("{} entries", store.len());
}
