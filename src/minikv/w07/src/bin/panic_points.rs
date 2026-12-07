// 7주차 2.1 -- 패닉 지점 찾기: 6주차까지의 코드에 숨어 있던 "죽는 자리"
//   cargo run --bin panic_points            세 가지를 안전하게 처리한 결과
//   cargo run --bin panic_points unwrap     None.unwrap()
//   cargo run --bin panic_points index      범위 밖 인덱스
//   cargo run --bin panic_points parse      숫자가 아닌 입력에 expect
fn main() {
    let words: Vec<&str> = "add 1".split_whitespace().collect();
    let mode = std::env::args().nth(1).unwrap_or_default();

    match mode.as_str() {
        "unwrap" => {
            let third: Option<&&str> = words.get(2);
            println!("{}", third.unwrap()); // 패닉
        }
        "index" => {
            println!("{}", words[2]); // 패닉
        }
        "parse" => {
            let n: i64 = "one".parse().expect("not a number"); // 패닉
            println!("{n}");
        }
        _ => {
            // 같은 상황을 값으로 다룬다
            match words.get(2) {
                Some(word) => println!("third = {word}"),
                None => println!("third = (missing)"),
            }
            match "one".parse::<i64>() {
                Ok(n) => println!("n = {n}"),
                Err(e) => println!("parse failed: {e}"),
            }
            println!("no panic");
        }
    }
}
