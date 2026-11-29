// 2주차 2.1 -- minikv 시작: 배너와 카운터 (변수, 가변성, 상수, shadowing)
const VERSION: &str = "0.2.0"; // 상수: 타입을 반드시 적는다

fn main() {
    println!("minikv {VERSION}");

    let mut count = 0; // mut 이 없으면 아래 += 가 컴파일되지 않는다 (errors/e0384_mut.rs)
    count += 1;
    count += 1;

    let line = "  help  ";
    let line = line.trim(); // shadowing: 같은 이름, 새 변수
    println!("[{line}] {count} commands");
}
