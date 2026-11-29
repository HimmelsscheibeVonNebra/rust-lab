// E0382: push 가 line 의 소유권을 가져간 뒤에는 line 을 쓸 수 없다.
// 고치기: history.push(line.clone());  또는 println! 을 push 앞으로.
fn main() {
    let mut history: Vec<String> = Vec::new();
    let line = String::from("set name Alice");
    history.push(line);
    println!("{line}");
}
