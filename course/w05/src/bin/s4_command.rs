// 5주차 2.4 -- Command 와 match: 열거형으로 명령을 표현하고 빠짐없이 처리한다
use std::io::{self, Write};

#[derive(Debug)]
struct Entry {
    key: String,
    value: String,
}

#[derive(Debug)]
struct Store {
    entries: Vec<Entry>,
}

impl Store {
    /// 연관 함수(associated function): self 가 없다. Store::new() 로 부른다.
    fn new() -> Store {
        Store { entries: Vec::new() }
    }

    /// &mut self: 저장소를 고친다. 같은 키가 있으면 값을 바꾼다.
    fn set(&mut self, key: String, value: String) {
        for entry in &mut self.entries {
            if entry.key == key {
                entry.value = value;
                return;
            }
        }
        self.entries.push(Entry { key, value });
    }

    /// &self: 읽기만 한다.
    fn len(&self) -> usize {
        self.entries.len()
    }

    /// 없을 수도 있는 값: Option<&str>
    fn get(&self, key: &str) -> Option<&str> {
        for entry in &self.entries {
            if entry.key == key {
                return Some(&entry.value);
            }
        }
        None
    }

    /// 지운 값을 돌려준다 (없었으면 None)
    fn remove(&mut self, key: &str) -> Option<String> {
        for (i, entry) in self.entries.iter().enumerate() {
            if entry.key == key {
                return Some(self.entries.remove(i).value);
            }
        }
        None
    }
}

#[derive(Debug)]
enum Command {
    Set { key: String, value: String }, // 이름 있는 필드
    Get(String),                         // 값 하나
    Del(String),
    Help,                                // 값 없음
    Quit,
    Unknown(String),
}

fn parse(line: &str) -> Command {
    let mut words = line.split_whitespace();
    let Some(name) = words.next() else {
        return Command::Unknown(String::new());
    };
    match name {
        "set" => {
            let (Some(key), Some(value)) = (words.next(), words.next()) else {
                return Command::Unknown(line.to_string());
            };
            Command::Set { key: key.to_string(), value: value.to_string() }
        }
        "get" => match words.next() {
            Some(key) => Command::Get(key.to_string()),
            None => Command::Unknown(line.to_string()),
        },
        "del" => match words.next() {
            Some(key) => Command::Del(key.to_string()),
            None => Command::Unknown(line.to_string()),
        },
        "help" => Command::Help,
        "quit" => Command::Quit,
        other => Command::Unknown(other.to_string()),
    }
}

fn main() {
    let mut store = Store::new();
    loop {
        print!("> ");
        io::stdout().flush().expect("flush failed");
        let mut line = String::new();
        if io::stdin().read_line(&mut line).expect("read failed") == 0 {
            break;
        }
        // variant 하나를 지우면 E0004 (errors/e0004_match.rs)
        match parse(&line) {
            Command::Set { key, value } => {
                store.set(key, value);
                println!("OK");
            }
            Command::Get(key) => match store.get(&key) {
                Some(value) => println!("{value}"),
                None => println!("(nil)"),
            },
            Command::Del(key) => match store.remove(&key) {
                Some(_) => println!("1"),
                None => println!("0"),
            },
            Command::Help => println!("commands: set <k> <v>, get <k>, del <k>, help, quit"),
            Command::Quit => break,
            Command::Unknown(what) => println!("unknown command: {}", what.trim()),
        }
    }
    println!("{} entries", store.len());
}
