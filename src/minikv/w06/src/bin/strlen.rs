// 6주차 2.3 -- strlen: 바이트와 글자. String 은 UTF-8 바이트의 벡터다.
fn main() {
    for text in ["Rust", "홍길동", "naïve", "🦀"] {
        println!(
            "{text:<6} bytes={:<2} chars={:<2} first={:?} bytes={:?}",
            text.len(),
            text.chars().count(),
            text.chars().next(),
            text.as_bytes()
        );
    }

    // 인덱스로는 글자를 꺼낼 수 없다:  let c = text[0];  // 컴파일 오류 (E0277)
    let name = String::from("홍길동");
    let family: String = name.chars().take(1).collect();
    println!("성: {family}");

    // Vec<String> 과 join
    let mut words: Vec<String> = Vec::new();
    for w in "set 이름 홍길동".split_whitespace() {
        words.push(w.to_uppercase());
    }
    println!("{}", words.join("|"));
}
