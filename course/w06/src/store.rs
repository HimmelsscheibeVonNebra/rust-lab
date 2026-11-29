//! 6주차 2.2 / 2.4 -- 저장소 모듈. Vec<Entry> 를 HashMap 으로 교체했다.
use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct Store {
    // 필드는 비공개: 밖에서는 아래 메서드로만 다룬다
    entries: HashMap<String, String>,
}

impl Store {
    pub fn new() -> Store {
        Store { entries: HashMap::new() }
    }

    /// 이전 값을 돌려준다 (새 키였으면 None).
    pub fn set(&mut self, key: String, value: String) -> Option<String> {
        self.entries.insert(key, value)
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        // Option<&String> -> Option<&str>
        self.entries.get(key).map(|v| v.as_str())
    }

    pub fn remove(&mut self, key: &str) -> Option<String> {
        self.entries.remove(key)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 키를 정렬해서 돌려준다 (HashMap 의 순회 순서는 정해져 있지 않다).
    pub fn keys(&self) -> Vec<&str> {
        let mut keys: Vec<&str> = self.entries.keys().map(|k| k.as_str()).collect();
        keys.sort();
        keys
    }

    /// 값의 글자 수 (바이트 수가 아니다).
    pub fn strlen(&self, key: &str) -> Option<usize> {
        self.get(key).map(|v| v.chars().count())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_overwrites_and_returns_old_value() {
        let mut store = Store::new();
        assert_eq!(store.set("name".to_string(), "Alice".to_string()), None);
        assert_eq!(store.set("name".to_string(), "Bob".to_string()), Some("Alice".to_string()));
        assert_eq!(store.get("name"), Some("Bob"));
        assert_eq!(store.len(), 1);
    }

    #[test]
    fn remove_returns_value_once() {
        let mut store = Store::new();
        store.set("k".to_string(), "v".to_string());
        assert_eq!(store.remove("k"), Some("v".to_string()));
        assert_eq!(store.remove("k"), None);
        assert!(store.is_empty());
    }

    #[test]
    fn keys_are_sorted() {
        let mut store = Store::new();
        for k in ["b", "c", "a"] {
            store.set(k.to_string(), String::new());
        }
        assert_eq!(store.keys(), ["a", "b", "c"]);
    }

    #[test]
    fn strlen_counts_chars() {
        let mut store = Store::new();
        store.set("이름".to_string(), "홍길동".to_string());
        assert_eq!(store.strlen("이름"), Some(3));
        assert_eq!(store.get("이름").map(|v| v.len()), Some(9));
    }
}
