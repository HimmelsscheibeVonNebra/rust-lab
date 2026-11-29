// 5주차 2.3 -- get 과 del: Option<T>, match, if let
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

    /// 없을 수도 있는 값: Option<&str>
    fn get(&self, key: &str) -> Option<&str> {
        for entry in &self.entries {
            if entry.key == key {
                return Some(&entry.value);
            }
        }
        None
    }

    /// 지운 값을 돌려준다 (없었으면 None)
    fn remove(&mut self, key: &str) -> Option<String> {
        for (i, entry) in self.entries.iter().enumerate() {
            if entry.key == key {
                return Some(self.entries.remove(i).value);
            }
        }
        None
    }
}

fn main() {
    let mut store = Store::new();
    store.set(String::from("name"), String::from("Alice"));

    // match: 두 경우를 모두 다뤄야 컴파일된다
    match store.get("name") {
        Some(value) => println!("name = {value}"),
        None => println!("name = (nil)"),
    }
    // if let: 한 경우만 관심 있을 때
    if let Some(value) = store.get("lang") {
        println!("lang = {value}");
    } else {
        println!("lang = (nil)");
    }
    // 기본값 주기
    println!("lang = {}", store.get("lang").unwrap_or("unknown"));

    println!("del name -> {:?}", store.remove("name"));
    println!("del name -> {:?}", store.remove("name"));
    println!("{} entries", store.len());
}
