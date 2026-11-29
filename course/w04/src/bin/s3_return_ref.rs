// 4주차 2.3 -- 참조자를 반환할 때: 입력에서 빌린 것만 돌려줄 수 있다
fn longest(history: &[String]) -> &str {
    let mut best = "";
    for line in history {
        if line.len() > best.len() {
            best = line;
        }
    }
    best // history 안의 문자열을 가리킨다: history 가 살아 있는 동안 유효
}

// 지역 변수의 참조자는 돌려줄 수 없다 (errors/e0106_dangle.rs).
// 새로 만든 값은 소유권째로 돌려준다.
fn make_banner() -> String {
    let s = String::from("minikv 0.4.0");
    s
}

fn main() {
    let history = vec![String::from("help"), String::from("set name Alice")];
    println!("longest = {}", longest(&history));
    println!("{}", make_banner());
}
