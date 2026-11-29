//! 7주차 2.3 -- save 와 load: Result 와 ? 연산자
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Write;

use crate::error::KvError;

#[derive(Debug, Default)]
pub struct Store {
    entries: HashMap<String, String>,
}

impl Store {
    pub fn new() -> Store {
        Store::default()
    }

    pub fn set(&mut self, key: String, value: String) -> Option<String> {
        self.entries.insert(key, value)
    }

    pub fn get(&self, key: &str) -> Option<&str> {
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

    pub fn keys(&self) -> Vec<&str> {
        let mut keys: Vec<&str> = self.entries.keys().map(|k| k.as_str()).collect();
        keys.sort();
        keys
    }

    /// 한 줄에 "키<TAB>값". 쓴 항목 수를 돌려준다.
    pub fn save(&self, path: &str) -> Result<usize, KvError> {
        let mut file = File::create(path)?; // io::Error -> KvError::Io (From)
        for key in self.keys() {
            writeln!(file, "{key}\t{}", self.entries[key])?;
        }
        Ok(self.len())
    }

    /// 읽은 항목 수를 돌려준다. 형식이 틀린 줄을 만나면 그 줄 번호와 함께 실패한다.
    pub fn load(&mut self, path: &str) -> Result<usize, KvError> {
        let text = fs::read_to_string(path)?;
        let mut loaded = HashMap::new();
        for (i, line) in text.lines().enumerate() {
            let Some((key, value)) = line.split_once('\t') else {
                return Err(KvError::BadLine { line: i + 1 });
            };
            loaded.insert(key.to_string(), value.to_string());
        }
        // 전부 읽은 뒤에만 반영한다: 중간에 실패하면 저장소는 그대로다
        let n = loaded.len();
        self.entries.extend(loaded);
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> String {
        std::env::temp_dir().join(name).to_str().unwrap().to_string()
    }

    #[test]
    fn save_then_load_round_trips() {
        let path = temp("minikv-w07-roundtrip.tsv");
        let mut a = Store::new();
        a.set("name".to_string(), "Alice".to_string());
        a.set("이름".to_string(), "홍길동".to_string());
        assert_eq!(a.save(&path).unwrap(), 2);

        let mut b = Store::new();
        assert_eq!(b.load(&path).unwrap(), 2);
        assert_eq!(b.get("이름"), Some("홍길동"));
    }

    #[test]
    fn missing_file_is_io_error() {
        let mut store = Store::new();
        let err = store.load("/no/such/file").unwrap_err();
        assert!(matches!(err, KvError::Io(_)));
    }

    #[test]
    fn bad_line_reports_line_number_and_changes_nothing() {
        let path = temp("minikv-w07-bad.tsv");
        std::fs::write(&path, "a\t1\nno tab here\n").unwrap();
        let mut store = Store::new();
        assert!(matches!(store.load(&path), Err(KvError::BadLine { line: 2 })));
        assert!(store.is_empty());
    }
}
