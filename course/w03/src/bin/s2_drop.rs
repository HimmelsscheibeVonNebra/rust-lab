// 3주차 2.2 -- 값이 사라지는 순간: 스코프가 끝나면 drop 이 불린다
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let _outer = Noisy("outer");
    {
        let _a = Noisy("a");
        let _b = Noisy("b");
        let c = Noisy("c");
        drop(c); // 미리 버릴 수도 있다 (소유권을 drop 함수에 넘긴다)
        println!("end of block");
    } // 여기서 b, a 순서로 (선언의 반대 순서) 버려진다
    println!("end of main");
}
