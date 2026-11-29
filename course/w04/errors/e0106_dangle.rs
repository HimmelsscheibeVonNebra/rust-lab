// E0106: 지역 변수 s 는 함수가 끝나면 사라진다. 그 참조자는 돌려줄 수 없다.
// 고치기: 반환 타입을 String 으로 바꾸고 s 를 그대로 돌려준다.
fn longest_line() -> &String {
    let s = String::from("set name Alice");
    &s
}
fn main() {
    println!("{}", longest_line());
}
