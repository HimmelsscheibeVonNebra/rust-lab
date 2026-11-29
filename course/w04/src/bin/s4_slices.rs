// 4주차 2.4 -- 줄 나누기: 문자열 슬라이스 &str
/// "set name Alice" -> ("set", "name Alice")
fn split_command(line: &str) -> (&str, &str) {
    let line = line.trim();
    match line.find(' ') {
        Some(i) => (&line[..i], line[i + 1..].trim_start()),
        None => (line, ""),
    }
}

fn main() {
    let (name, rest) = split_command("set 이름 홍길동");
    let (key, value) = split_command(rest);
    println!("[{name}] [{key}] [{value}]");
    // len() 은 바이트 수, chars().count() 는 글자 수
    println!("{} bytes, {} chars", value.len(), value.chars().count());
    assert_eq!(split_command("help"), ("help", ""));

    // 슬라이스는 글자 경계에서만 자를 수 있다:  cargo run --bin s4_slices boundary
    if std::env::args().nth(1).as_deref() == Some("boundary") {
        let cut: usize = "1".parse().unwrap();
        println!("{}", &value[..cut]); // 패닉: '홍' 은 3바이트
    }
}
