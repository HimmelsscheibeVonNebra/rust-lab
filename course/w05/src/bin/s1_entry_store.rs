// 5주차 2.1 -- Entry 와 Store: 구조체 정의, 생성, 필드 접근, derive(Debug)
#[derive(Debug)]
struct Entry {
    key: String,
    value: String,
}

#[derive(Debug)]
struct Store {
    entries: Vec<Entry>,
}

fn main() {
    let key = String::from("name");
    let value = String::from("Alice");
    let entry = Entry { key, value }; // 필드 이름과 변수 이름이 같으면 줄여 쓴다
    println!("{} = {}", entry.key, entry.value);

    let mut store = Store { entries: Vec::new() };
    store.entries.push(entry);
    store.entries.push(Entry { key: String::from("lang"), value: String::from("Rust") });

    println!("{store:?}"); // 한 줄
    println!("{store:#?}"); // 여러 줄 (pretty)
}
