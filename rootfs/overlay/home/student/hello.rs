// 자유 실습: rustc hello.rs && ./hello
use std::io;

fn main() {
    println!("What is your name?");
    let mut name = String::new();
    io::stdin().read_line(&mut name).expect("failed to read");
    println!("Hello, {}!", name.trim());
}
