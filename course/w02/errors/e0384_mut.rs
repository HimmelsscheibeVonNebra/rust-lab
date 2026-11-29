// E0384: mut 없는 변수에 다시 대입할 수 없다.  고치기: `let mut count = 0;`
fn main() {
    let count = 0;
    count += 1;
    println!("{count}");
}
