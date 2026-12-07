use minikv::{Engine, KvError, MemStore, ParseError, Reply, kv};

fn engine() -> Engine {
    Engine::new(Box::new(MemStore::default()))
}

#[test]
fn set_get_del_round_trip() -> Result<(), KvError> {
    let mut e = engine();
    assert_eq!(e.run_line("set name Alice")?, Reply::Ok);
    assert_eq!(e.run_line("get name")?, Reply::Value(Some("Alice".into())));
    assert_eq!(e.run_line("del name")?, Reply::Value(Some("Alice".into())));
    assert_eq!(e.run_line("get name")?, Reply::Value(None));
    Ok(())
}

#[test]
fn incr_counts_and_rejects_text() {
    let mut e = engine();
    assert_eq!(e.run_line("incr hits").unwrap(), Reply::Integer(1));
    assert_eq!(e.run_line("incr hits").unwrap(), Reply::Integer(2));
    e.run_line("set name Alice").unwrap();
    assert!(matches!(e.run_line("incr name"), Err(KvError::NotAnInteger { .. })));
}

#[test]
fn errors_do_not_panic() {
    let mut e = engine();
    assert!(matches!(e.run_line("fly away"), Err(KvError::Parse(ParseError::UnknownCommand(_)))));
    assert!(matches!(e.run_line("get"), Err(KvError::Parse(ParseError::MissingArgument("key")))));
}

#[test]
fn scan_with_filter_and_closure() {
    let store = kv! { "user:1" => "alice", "user:2" => "tmp-bob", "cfg" => "alice" };
    let mut e = Engine::new(Box::new(store));
    assert_eq!(
        e.run_line("scan prefix:user and not contains:tmp").unwrap(),
        Reply::List(vec!["user:1=alice".into()])
    );
    let min = 5;
    let long_values = e.scan_where(|_, v| v.len() > min);
    assert_eq!(long_values, vec![("user:2".to_string(), "tmp-bob".to_string())]);
    assert_eq!(e.run_line("keys").unwrap().to_string(), "cfg, user:1, user:2");
}

#[test]
fn korean_values_and_export() {
    let mut e = engine();
    e.run_line("set 이름 홍길동").unwrap();
    assert_eq!(e.run_line("strlen 이름").unwrap().to_string(), "9 bytes, 3 chars");
    let json = e.run_line("export").unwrap().to_string();
    assert!(json.contains("\"이름\":\"홍길동\""), "{json}");
}
