// 1주차 2.1 -- 컴파일러가 잡아 주는 버그
// 벡터를 다른 변수로 옮긴(move) 뒤 원래 이름으로 다시 쓰면 컴파일되지 않는다.
// 고치는 방법 두 가지: (1) 마지막 줄을 지운다  (2) `let moved = names.clone();`
fn main() {
    let names = vec![String::from("alice"), String::from("bob")];
    let moved = names;
    println!("{:?}", moved);
    println!("{:?}", names);
}
