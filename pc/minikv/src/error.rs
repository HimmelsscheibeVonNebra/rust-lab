use std::fmt;
use std::io;

#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    Empty,
    UnknownCommand(String),
    MissingArgument(&'static str),
    BadFilter(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "빈 명령입니다"),
            ParseError::UnknownCommand(name) => write!(f, "알 수 없는 명령: {name}"),
            ParseError::MissingArgument(what) => write!(f, "인자가 부족합니다: {what}"),
            ParseError::BadFilter(expr) => write!(f, "조건을 해석할 수 없습니다: {expr}"),
        }
    }
}

impl std::error::Error for ParseError {}

#[derive(Debug)]
pub enum KvError {
    Parse(ParseError),
    Io(io::Error),
    NotAnInteger { key: String, value: String },
    Corrupt { line: usize },
}

impl fmt::Display for KvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KvError::Parse(e) => write!(f, "{e}"),
            KvError::Io(e) => write!(f, "입출력 오류: {e}"),
            KvError::NotAnInteger { key, value } => {
                write!(f, "{key}의 값 {value:?}는 정수가 아닙니다")
            }
            KvError::Corrupt { line } => write!(f, "로그 {line}번째 줄이 손상되었습니다"),
        }
    }
}

impl std::error::Error for KvError {}

impl From<ParseError> for KvError {
    fn from(e: ParseError) -> Self {
        KvError::Parse(e)
    }
}

impl From<io::Error> for KvError {
    fn from(e: io::Error) -> Self {
        KvError::Io(e)
    }
}

/// 같은 오류 타입을 thiserror로 쓴 모습 (7주차 2.4에서 나란히 비교).
#[derive(Debug, thiserror::Error)]
pub enum KvError2 {
    #[error("{0}")]
    Parse(#[from] ParseError),
    #[error("입출력 오류: {0}")]
    Io(#[from] io::Error),
    #[error("{key}의 값 {value:?}는 정수가 아닙니다")]
    NotAnInteger { key: String, value: String },
}
