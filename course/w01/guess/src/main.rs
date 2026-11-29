// 1주차 2.4 -- 숫자 맞히기 (TRPL 2장)
use std::cmp::Ordering;
use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

/// 1..=100 사이의 수 하나.
/// PC에서는 rand 크레이트를 쓴다:  rand::rng().random_range(1..=100)
/// 여기서는 현재 시각의 나노초를 쓴다 (실습용: 진짜 난수가 아니다).
fn secret_number() -> u32 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock went backwards")
        .subsec_nanos();
    nanos % 100 + 1
}

fn main() {
    println!("Guess the number!");
    let secret_number = secret_number();
    let mut tries = 0;
    loop {
        println!("Please input your guess.");
        let mut guess = String::new();
        // read_line 은 읽은 바이트 수를 돌려준다. 0 이면 입력이 끝난 것이다.
        if io::stdin().read_line(&mut guess).expect("Failed to read line") == 0 {
            println!("(secret was {secret_number})");
            break;
        }
        // 같은 이름으로 다시 선언(shadowing): String -> u32
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue, // 숫자가 아니면 다시 묻는다
        };
        tries += 1;
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win! ({tries} tries)");
                break;
            }
        }
    }
}
