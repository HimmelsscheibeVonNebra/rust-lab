use std::collections::BTreeMap;
use std::fmt;
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::command::Command;
use crate::error::KvError;
use crate::filter::Filter;
use crate::recent::Recent;
use crate::store::Storage;

#[derive(Debug, PartialEq)]
pub enum Reply {
    Ok,
    Value(Option<String>),
    Integer(i64),
    List(Vec<String>),
    Text(String),
    Bye,
}

impl fmt::Display for Reply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Reply::Ok => write!(f, "OK"),
            Reply::Value(Some(v)) => write!(f, "{v}"),
            Reply::Value(None) => write!(f, "(nil)"),
            Reply::Integer(n) => write!(f, "{n}"),
            Reply::List(items) if items.is_empty() => write!(f, "(empty)"),
            Reply::List(items) => write!(f, "{}", items.join(", ")),
            Reply::Text(t) => write!(f, "{t}"),
            Reply::Bye => write!(f, "bye"),
        }
    }
}

/// `export` 명령이 내보내는 모양. derive 매크로가 직렬화 코드를 만든다 (15주차).
#[derive(Serialize)]
struct Snapshot {
    version: &'static str,
    entries: BTreeMap<String, String>,
}

pub struct Engine {
    store: Box<dyn Storage>,
    history: Recent<String>,
    timings: Recent<Duration>,
}

impl Engine {
    pub fn new(store: Box<dyn Storage>) -> Self {
        Engine { store, history: Recent::new(100), timings: Recent::new(100) }
    }

    pub fn run_line(&mut self, line: &str) -> Result<Reply, KvError> {
        let started = Instant::now();
        let cmd: Command = line.parse()?; // ParseError -> KvError (From)
        self.history.push(line.trim().to_string());
        let reply = self.execute(cmd);
        self.timings.push(started.elapsed());
        reply
    }

    /// 조건을 클로저로 받아 거른다 (11주차).
    pub fn scan_where<P>(&self, pred: P) -> Vec<(String, String)>
    where
        P: Fn(&str, &str) -> bool,
    {
        let mut rows: Vec<(String, String)> =
            self.store.entries().into_iter().filter(|(k, v)| pred(k, v)).collect();
        rows.sort();
        rows
    }

    pub fn execute(&mut self, cmd: Command) -> Result<Reply, KvError> {
        match cmd {
            Command::Set { key, value } => {
                self.store.set(key, value)?;
                Ok(Reply::Ok)
            }
            Command::Get(key) => Ok(Reply::Value(self.store.get(&key))),
            Command::Del(key) => Ok(Reply::Value(self.store.remove(&key)?)),
            Command::Incr(key) => {
                let current = self.store.get(&key).unwrap_or_else(|| "0".to_string());
                let n: i64 = current
                    .parse()
                    .map_err(|_| KvError::NotAnInteger { key: key.clone(), value: current.clone() })?;
                let next = n + 1;
                self.store.set(key, next.to_string())?;
                Ok(Reply::Integer(next))
            }
            Command::StrLen(key) => match self.store.get(&key) {
                Some(v) => Ok(Reply::Text(format!("{} bytes, {} chars", v.len(), v.chars().count()))),
                None => Ok(Reply::Value(None)),
            },
            Command::Keys => {
                Ok(Reply::List(self.scan_where(|_, _| true).into_iter().map(|(k, _)| k).collect()))
            }
            Command::Count => Ok(Reply::Integer(self.store.len() as i64)),
            Command::Scan(expr) => {
                let filter = Filter::parse(&expr)?;
                let rows = self.scan_where(|k, v| filter.matches(k, v));
                Ok(Reply::List(rows.into_iter().map(|(k, v)| format!("{k}={v}")).collect()))
            }
            Command::Export => {
                let snapshot = Snapshot {
                    version: env!("CARGO_PKG_VERSION"),
                    entries: self.store.entries().into_iter().collect(),
                };
                let json = serde_json::to_string(&snapshot).map_err(std::io::Error::other)?;
                Ok(Reply::Text(json))
            }
            Command::History => Ok(Reply::List(self.history.iter().cloned().collect())),
            Command::Stats => {
                let avg = self.timings.average().unwrap_or_default();
                Ok(Reply::Text(format!("{} commands, avg {:?}", self.timings.len(), avg)))
            }
            Command::Help => Ok(Reply::Text(
                "set get del incr strlen keys count scan export history stats quit".to_string(),
            )),
            Command::Quit => Ok(Reply::Bye),
        }
    }
}
