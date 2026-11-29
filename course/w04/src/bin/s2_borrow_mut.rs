// 4주차 2.2 -- 빌려서 고치기: &mut T 는 한 번에 하나만
fn record(history: &mut Vec<String>, line: &str) {
    history.push(line.to_string());
}

fn main() {
    let mut history = Vec::new();
    record(&mut history, "set name Alice");
    record(&mut history, "set 이름 홍길동");

    let first = &history[0]; // 읽기 대여 시작
    println!("first = {first}"); // 마지막 사용: 여기서 대여가 끝난다 (NLL)
    record(&mut history, "quit"); // 그래서 이 가변 대여는 문제없다
    // 위 두 줄의 순서를 바꾸면 E0502 (errors/e0502_push_while_borrowed.rs)

    println!("{history:?}");
}
