// E0004: match 는 모든 variant 를 다뤄야 한다. Del 이 빠졌다.
// 고치기: `Command::Del(k) => { ... }` 를 추가하거나 `_ => ...` 로 나머지를 받는다.
enum Command {
    Get(String),
    Del(String),
    Quit,
}
fn run(c: Command) -> bool {
    match c {
        Command::Get(k) => {
            println!("get {k}");
            true
        }
        Command::Quit => false,
    }
}
fn main() {
    run(Command::Del(String::from("a")));
}
