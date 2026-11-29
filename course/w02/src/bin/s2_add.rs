// 2주차 2.2 -- add 명령과 정수 오버플로 (정수 타입, 튜플, parse)
fn main() {
    let pair = ("9223372036854775807", "1"); // 튜플: i64 의 최댓값과 1
    let a: i64 = pair.0.parse().expect("not a number");
    let b: i64 = pair.1.parse().expect("not a number");

    // checked_add: 넘치면 None
    match a.checked_add(b) {
        Some(sum) => println!("{a} + {b} = {sum}"),
        None => println!("{a} + {b} = overflow"),
    }
    // wrapping_add: 넘치면 반대쪽 끝으로 돌아간다
    println!("wrapping: {}", a.wrapping_add(b));

    // 그냥 + 를 쓰면? 디버그 빌드는 패닉, 릴리스 빌드는 조용히 돌아간다.
    let small: u8 = "255".parse().expect("not a number");
    let one: u8 = "1".parse().expect("not a number");
    println!("u8: {}", small + one);
}
