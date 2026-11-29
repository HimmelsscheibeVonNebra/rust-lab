// E0502: 원소의 참조자(first)가 살아 있는 동안 벡터를 고칠 수 없다.
// push 가 버퍼를 옮기면 first 는 해제된 메모리를 가리키게 되기 때문이다.
fn main() {
    let mut history = vec![String::from("help")];
    let first = &history[0];
    history.push(String::from("quit"));
    println!("{first}");
}
