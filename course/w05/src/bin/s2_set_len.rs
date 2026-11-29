// 5주차 2.2 -- set 과 len: impl 블록, &self 와 &mut self
#[derive(Debug)]
struct Entry {
    key: String,
    value: String,
}

#[derive(Debug)]
struct Store {
    entries: Vec<Entry>,
}

impl Store {
    /// 연관 함수(associated function): self 가 없다. Store::new() 로 부른다.
    fn new() -> Store {
        Store { entries: Vec::new() }
    }

    /// &mut self: 저장소를 고친다. 같은 키가 있으면 값을 바꾼다.
    fn set(&mut self, key: String, value: String) {
        for entry in &mut self.entries {
            if entry.key == key {
                entry.value = value;
                return;
            }
        }
        self.entries.push(Entry { key, value });
    }

    /// &self: 읽기만 한다.
    fn len(&self) -> usize {
        self.entries.len()
    }
}

fn main() {
    let mut store = Store::new();
    store.set(String::from("name"), String::from("Alice"));
    store.set(String::from("name"), String::from("Bob")); // 덮어쓰기
    store.set(String::from("lang"), String::from("Rust"));
    println!("{} entries", store.len());
    println!("{store:?}");
}
