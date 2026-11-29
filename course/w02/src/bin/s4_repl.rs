// 2주차 2.4 -- 명령 루프 완성 (loop, while, for, if / else if)
use std::io::{self, Write};

const VERSION: &str = "0.2.0";

/// 프롬프트를 출력하고 한 줄을 읽는다. 입력이 끝나면 빈 문자열을 돌려준다.
fn prompt() -> String {
    print!("> ");
    io::stdout().flush().expect("flush failed");
    let mut line = String::new();
    io::stdin().read_line(&mut line).expect("read failed");
    line
}

fn print_help() {
    println!("commands: help, add <a> <b>, repeat <n> <text>, quit");
}

fn main() {
    println!("minikv {VERSION}");
    let mut count = 0;
    loop {
        let line = prompt();
        if line.is_empty() {
            break; // 입력의 끝 (Ctrl+D)
        }
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        count += 1;
        let mut words = line.split_whitespace();
        let name = words.next().unwrap_or("");
        if name == "help" {
            print_help();
        } else if name == "add" {
            let a: i64 = words.next().unwrap_or("0").parse().expect("not a number");
            let b: i64 = words.next().unwrap_or("0").parse().expect("not a number");
            match a.checked_add(b) {
                Some(sum) => println!("{sum}"),
                None => println!("overflow"),
            }
        } else if name == "repeat" {
            let n: u32 = words.next().unwrap_or("1").parse().expect("not a number");
            let text = words.next().unwrap_or("");
            for _ in 0..n {
                println!("{text}");
            }
        } else if name == "quit" {
            break;
        } else {
            println!("unknown command: {name}");
        }
    }
    println!("{count} commands");
}
