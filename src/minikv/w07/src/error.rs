//! 7주차 2.4 -- KvError: 이 프로그램에서 날 수 있는 오류를 한 타입으로 모은다.
use std::fmt;
use std::io;

#[derive(Debug)]
pub enum KvError {
    /// 빈 줄
    Empty,
    /// 모르는 명령
    UnknownCommand(String),
    /// 인자가 모자란 명령
    MissingArgument { command: &'static str, usage: &'static str },
    /// 저장 파일의 형식이 틀렸다
    BadLine { line: usize },
    /// 파일을 읽거나 쓰다가 난 오류
    Io(io::Error),
}

// 사용자에게 보여 줄 문장
impl fmt::Display for KvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KvError::Empty => write!(f, "empty command"),
            KvError::UnknownCommand(name) => write!(f, "unknown command: {name}"),
            KvError::MissingArgument { command, usage } => {
                write!(f, "{command}: missing argument (usage: {usage})")
            }
            KvError::BadLine { line } => write!(f, "bad line {line} in data file"),
            KvError::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

// 표준 Error 트레이트: 원인(source)을 따라갈 수 있게 한다
impl std::error::Error for KvError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            KvError::Io(e) => Some(e),
            _ => None,
        }
    }
}

// `?` 가 io::Error 를 KvError 로 바꿀 때 이 변환을 쓴다
impl From<io::Error> for KvError {
    fn from(e: io::Error) -> KvError {
        KvError::Io(e)
    }
}
