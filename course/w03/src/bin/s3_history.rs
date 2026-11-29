// 3주차 2.3 -- history: 이동(move)과 복사(clone, Copy)
fn main() {
    let mut history: Vec<String> = Vec::new();

    let line = String::from("set name Alice");
    history.push(line.clone()); // 복제본을 넘긴다: line 은 그대로 쓸 수 있다
    println!("still usable: {line}");

    history.push(line); // 이번에는 line 자체를 넘긴다 (move)
    // println!("{line}");  // <- 주석을 풀면 E0382 (errors/e0382_push.rs)

    // 정수는 Copy: 대입해도 원래 변수가 살아 있다
    let count: u64 = 1;
    let copied = count;
    println!("{count} {copied}");

    println!("{history:?}");
}
