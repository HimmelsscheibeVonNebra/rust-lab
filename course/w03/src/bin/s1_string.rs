// 3주차 2.1 -- String 들여다보기: 스택의 (포인터, 길이, 용량)과 힙의 버퍼
fn main() {
    let mut s = String::new();
    let mut last_cap = s.capacity();
    let mut last_ptr = s.as_ptr();
    let mut moves = 0;
    for _ in 0..40 {
        s.push_str("ab");
        if s.capacity() != last_cap {
            // 용량이 모자라면 더 큰 버퍼를 새로 잡고 내용을 옮긴다
            if s.as_ptr() != last_ptr {
                moves += 1;
            }
            println!("len={:>3} cap={:>3} ptr={:p}", s.len(), s.capacity(), s.as_ptr());
            last_cap = s.capacity();
            last_ptr = s.as_ptr();
        }
    }
    println!("buffer moved {moves} times");
    println!("String 자체의 크기(스택): {} bytes", std::mem::size_of::<String>());
}
