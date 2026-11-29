// 2주차 2.3 -- 함수로 나누기 (매개변수, 반환값, 문장과 식)
fn add(a: i64, b: i64) -> i64 {
    a + b // 세미콜론이 없다: 이 식의 값이 반환값 (errors/e0308_semicolon.rs)
}

fn describe(n: i64) -> &'static str {
    // if 도 식이다: 값이 있다
    if n < 0 { "negative" } else if n == 0 { "zero" } else { "positive" }
}

fn print_help() {
    println!("commands: help, add <a> <b>, repeat <n> <text>, quit");
}

fn main() {
    print_help();
    let sum = add(2, 40);
    println!("add(2, 40) = {sum} ({})", describe(sum));

    // 블록도 식이다
    let doubled = {
        let x = add(1, 2);
        x * 2
    };
    println!("doubled = {doubled}");
}
