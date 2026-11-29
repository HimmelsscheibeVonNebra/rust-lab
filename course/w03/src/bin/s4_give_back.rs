// 3주차 2.4 -- 넘겼다가 돌려받기: 소유권을 받은 함수가 반환값으로 돌려준다
fn record(mut history: Vec<String>, line: String) -> Vec<String> {
    history.push(line);
    history // 소유권을 호출한 쪽으로 돌려준다
}

fn total_len(history: Vec<String>) -> (Vec<String>, usize) {
    let mut n = 0;
    for line in &history {
        n += line.len();
    }
    (history, n) // 튜플로 같이 돌려주기: 번거롭다 -> 4주차의 참조자
}

fn main() {
    let history = Vec::new();
    let history = record(history, String::from("set name Alice"));
    let history = record(history, String::from("get name"));
    let (history, n) = total_len(history);
    println!("{history:?} = {n} bytes");
}
