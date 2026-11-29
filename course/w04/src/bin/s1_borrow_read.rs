// 4주차 2.1 -- 빌려서 읽기: &T 는 여러 개 있어도 된다
fn print_history(history: &[String]) {
    for (i, line) in history.iter().enumerate() {
        println!("{:>3}  {line}", i + 1);
    }
}

fn total_len(history: &[String]) -> usize {
    let mut n = 0;
    for line in history {
        n += line.len();
    }
    n
}

fn main() {
    let history = vec![String::from("set name Alice"), String::from("get name")];
    let a = &history;
    let b = &history; // 읽기 전용 참조자는 동시에 여러 개 가능
    print_history(a);
    println!("{} bytes", total_len(b));
    println!("{} lines (history 는 여전히 main 의 것)", history.len());
}
