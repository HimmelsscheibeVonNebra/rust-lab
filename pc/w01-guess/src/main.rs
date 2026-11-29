use std::cmp::Ordering;
use std::io;

use rand::prelude::*;

fn main() {
    println!("Guess the number!");
    let secret_number = rand::rng().random_range(1..=100);
    let mut tries = 0;
    loop {
        println!("Please input your guess.");
        let mut guess = String::new();
        if io::stdin().read_line(&mut guess).expect("Failed to read line") == 0 {
            println!("(secret was {secret_number})");
            break;
        }
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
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
