use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Lines, Write};
use std::path::Path;

use crate::error::KvError;

/// 저장 엔진이 지켜야 하는 약속 (9주차). `Send`는 13주차에 추가된다.
pub trait Storage: Send {
    fn get(&self, key: &str) -> Option<String>;
    fn set(&mut self, key: String, value: String) -> Result<(), KvError>;
    fn remove(&mut self, key: &str) -> Result<Option<String>, KvError>;
    fn entries(&self) -> Vec<(String, String)>;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[derive(Debug, Default)]
pub struct MemStore {
    map: HashMap<String, String>,
}

impl Storage for MemStore {
    fn get(&self, key: &str) -> Option<String> {
        self.map.get(key).cloned()
    }
    fn set(&mut self, key: String, value: String) -> Result<(), KvError> {
        self.map.insert(key, value);
        Ok(())
    }
    fn remove(&mut self, key: &str) -> Result<Option<String>, KvError> {
        Ok(self.map.remove(key))
    }
    fn entries(&self) -> Vec<(String, String)> {
        self.map.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }
    fn len(&self) -> usize {
        self.map.len()
    }
}

/// 로그 파일의 한 줄.
#[derive(Debug, PartialEq)]
pub enum Record {
    Set { key: String, value: String },
    Del { key: String },
}

/// 로그를 한 줄씩 읽어 Record로 바꾸는 반복자 (11주차).
pub struct LogReader<R: BufRead> {
    lines: Lines<R>,
    line_no: usize,
}

impl<R: BufRead> LogReader<R> {
    pub fn new(reader: R) -> Self {
        LogReader { lines: reader.lines(), line_no: 0 }
    }
}

impl<R: BufRead> Iterator for LogReader<R> {
    type Item = Result<Record, KvError>;

    fn next(&mut self) -> Option<Self::Item> {
        let line = match self.lines.next()? {
            Ok(line) => line,
            Err(e) => return Some(Err(e.into())),
        };
        self.line_no += 1;
        let mut fields = line.splitn(3, '\t');
        let record = match (fields.next(), fields.next(), fields.next()) {
            (Some("set"), Some(key), Some(value)) => {
                Record::Set { key: key.to_string(), value: value.to_string() }
            }
            (Some("del"), Some(key), None) => Record::Del { key: key.to_string() },
            _ => return Some(Err(KvError::Corrupt { line: self.line_no })),
        };
        Some(Ok(record))
    }
}

/// 바뀔 때마다 로그 끝에 한 줄을 덧붙이는 저장소.
pub struct FileStore {
    map: HashMap<String, String>,
    writer: BufWriter<File>,
    appended: usize,
}

impl FileStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, KvError> {
        let path = path.as_ref();
        let mut map = HashMap::new();
        if path.exists() {
            let reader = BufReader::new(File::open(path)?);
            for record in LogReader::new(reader) {
                match record? {
                    Record::Set { key, value } => {
                        map.insert(key, value);
                    }
                    Record::Del { key } => {
                        map.remove(&key);
                    }
                }
            }
        }
        let file = OpenOptions::new().create(true).append(true).open(path)?;
        Ok(FileStore { map, writer: BufWriter::new(file), appended: 0 })
    }
}

impl Storage for FileStore {
    fn get(&self, key: &str) -> Option<String> {
        self.map.get(key).cloned()
    }
    fn set(&mut self, key: String, value: String) -> Result<(), KvError> {
        writeln!(self.writer, "set\t{key}\t{value}")?;
        self.appended += 1;
        self.map.insert(key, value);
        Ok(())
    }
    fn remove(&mut self, key: &str) -> Result<Option<String>, KvError> {
        writeln!(self.writer, "del\t{key}")?;
        self.appended += 1;
        Ok(self.map.remove(key))
    }
    fn entries(&self) -> Vec<(String, String)> {
        self.map.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }
    fn len(&self) -> usize {
        self.map.len()
    }
}

/// 스코프를 벗어날 때 버퍼를 비운다 (12주차 RAII).
impl Drop for FileStore {
    fn drop(&mut self) {
        match self.writer.flush() {
            Ok(()) => eprintln!("[FileStore] {}개 기록 저장", self.appended),
            Err(e) => eprintln!("[FileStore] 저장 실패: {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// 어떤 구현이든 같은 동작을 해야 한다 (9주차 제네릭 + 10주차 테스트).
    fn check_storage<S: Storage>(mut s: S) {
        assert!(s.is_empty());
        s.set("a".into(), "1".into()).unwrap();
        s.set("a".into(), "2".into()).unwrap();
        s.set("b".into(), "x".into()).unwrap();
        assert_eq!(s.len(), 2);
        assert_eq!(s.get("a"), Some("2".to_string()));
        assert_eq!(s.remove("b").unwrap(), Some("x".to_string()));
        assert_eq!(s.get("b"), None);
    }

    fn temp_path(name: &str) -> std::path::PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!("minikv-test-{}-{name}.log", std::process::id()));
        let _ = std::fs::remove_file(&p);
        p
    }

    #[test]
    fn mem_store_behaves() {
        check_storage(MemStore::default());
    }

    #[test]
    fn file_store_behaves_and_survives_reopen() {
        let path = temp_path("reopen");
        check_storage(FileStore::open(&path).unwrap());
        let reopened = FileStore::open(&path).unwrap();
        assert_eq!(reopened.get("a"), Some("2".to_string()));
        assert_eq!(reopened.len(), 1);
        drop(reopened);
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn log_reader_is_lazy() {
        let log = "set\ta\t1\nset\tb\t2\nbroken line\nset\tc\t3\n";
        let first_two: Result<Vec<Record>, KvError> = LogReader::new(Cursor::new(log)).take(2).collect();
        assert_eq!(first_two.unwrap().len(), 2); // 손상된 3번째 줄은 읽지도 않는다
        let all: Result<Vec<Record>, KvError> = LogReader::new(Cursor::new(log)).collect();
        assert!(matches!(all, Err(KvError::Corrupt { line: 3 })));
    }

    #[test]
    fn kv_macro_builds_a_store() {
        let store = crate::kv! { "name" => "Alice", "n" => 3 };
        assert_eq!(store.len(), 2);
        assert_eq!(store.get("n"), Some("3".to_string()));
    }
}
