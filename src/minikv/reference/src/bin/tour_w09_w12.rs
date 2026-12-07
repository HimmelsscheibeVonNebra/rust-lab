use std::cell::RefCell;
use std::ops::Deref;
use std::rc::{Rc, Weak};

use minikv::{KvError, MemStore, Storage};

// 9주차: 컴파일 시점에 엔진이 정해지는 제네릭 버전
struct Engine<S: Storage> {
    store: S,
}
impl<S: Storage> Engine<S> {
    fn put(&mut self, k: &str, v: &str) -> Result<(), KvError> {
        self.store.set(k.to_string(), v.to_string())
    }
}
fn open_default() -> impl Storage {
    MemStore::default()
}

// 12주차: 새 타입 + Deref
struct Key(String);
impl Key {
    fn new(raw: &str) -> Option<Key> {
        if raw.is_empty() || raw.contains(char::is_whitespace) { None } else { Some(Key(raw.to_string())) }
    }
}
impl Deref for Key {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}
fn show(key: &str) -> usize {
    key.len()
}

#[derive(Default, Debug)]
struct Stats {
    writes: u64,
}
struct Watcher {
    name: &'static str,
    stats: Weak<RefCell<Stats>>,
}

fn main() {
    let mut e = Engine { store: open_default() };
    e.put("a", "1").unwrap();
    println!("generic engine len = {}", e.store.len());

    let key = Key::new("user:1").unwrap();
    println!("deref coercion: {} / starts_with: {}", show(&key), key.starts_with("user"));
    assert!(Key::new("bad key").is_none());

    let stats = Rc::new(RefCell::new(Stats::default()));
    let for_store = Rc::clone(&stats);
    let for_repl = Rc::clone(&stats);
    for_store.borrow_mut().writes += 1;
    for_repl.borrow_mut().writes += 1;
    println!("strong = {}, writes = {}", Rc::strong_count(&stats), stats.borrow().writes);

    let watcher = Watcher { name: "w1", stats: Rc::downgrade(&stats) };
    println!("weak = {}, upgrade ok = {}", Rc::weak_count(&stats), watcher.stats.upgrade().is_some());
    drop(for_store);
    drop(for_repl);
    drop(stats);
    println!("{} after owners dropped: upgrade ok = {}", watcher.name, watcher.stats.upgrade().is_some());
}
