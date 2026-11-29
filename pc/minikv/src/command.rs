use std::fmt;
use std::str::FromStr;

use crate::error::ParseError;

/// 줄을 복사하지 않고 조각만 가리키는 파싱 결과 (10주차).
#[derive(Debug, PartialEq)]
pub struct Request<'a> {
    pub name: &'a str,
    pub args: Vec<&'a str>,
}

pub fn tokenize<'a>(line: &'a str) -> Option<Request<'a>> {
    let mut parts = line.split_whitespace();
    let name = parts.next()?;
    Some(Request { name, args: parts.collect() })
}

impl Request<'_> {
    pub fn arg(&self, i: usize, what: &'static str) -> Result<&str, ParseError> {
        self.args.get(i).copied().ok_or(ParseError::MissingArgument(what))
    }
}

pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

/// "set name Alice Kim" -> ("set", "name Alice Kim") (4주차).
pub fn split_command(line: &str) -> (&str, &str) {
    let line = line.trim();
    match line.find(char::is_whitespace) {
        Some(i) => (&line[..i], line[i..].trim_start()),
        None => (line, ""),
    }
}

/// 저장소에 내리는 명령.
///
/// ```
/// use minikv::Command;
/// let cmd: Command = "get name".parse().unwrap();
/// assert_eq!(cmd, Command::Get("name".to_string()));
/// ```
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Set { key: String, value: String },
    Get(String),
    Del(String),
    Incr(String),
    StrLen(String),
    Keys,
    Count,
    Scan(String),
    Export,
    History,
    Stats,
    Help,
    Quit,
}

fn required(rest: &str, what: &'static str) -> Result<String, ParseError> {
    if rest.is_empty() {
        Err(ParseError::MissingArgument(what))
    } else {
        Ok(rest.to_string())
    }
}

impl FromStr for Command {
    type Err = ParseError;

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let (name, rest) = split_command(line);
        if name.is_empty() {
            return Err(ParseError::Empty);
        }
        match name.to_ascii_lowercase().as_str() {
            "set" => {
                let (key, value) = split_command(rest);
                let key = required(key, "key")?;
                let value = required(value, "value")?;
                Ok(Command::Set { key, value })
            }
            "get" => Ok(Command::Get(required(rest, "key")?)),
            "del" => Ok(Command::Del(required(rest, "key")?)),
            "incr" => Ok(Command::Incr(required(rest, "key")?)),
            "strlen" => Ok(Command::StrLen(required(rest, "key")?)),
            "keys" => Ok(Command::Keys),
            "count" => Ok(Command::Count),
            "scan" => Ok(Command::Scan(rest.to_string())),
            "export" => Ok(Command::Export),
            "history" => Ok(Command::History),
            "stats" => Ok(Command::Stats),
            "help" => Ok(Command::Help),
            "quit" | "exit" => Ok(Command::Quit),
            other => Err(ParseError::UnknownCommand(other.to_string())),
        }
    }
}

impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Command::Set { key, value } => write!(f, "set {key} {value}"),
            Command::Get(key) => write!(f, "get {key}"),
            Command::Del(key) => write!(f, "del {key}"),
            Command::Incr(key) => write!(f, "incr {key}"),
            Command::StrLen(key) => write!(f, "strlen {key}"),
            Command::Scan(expr) => write!(f, "scan {expr}"),
            other => write!(f, "{}", format!("{other:?}").to_lowercase()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_set_with_spaces_in_value() {
        let cmd: Command = "set name Alice Kim".parse().unwrap();
        assert_eq!(cmd, Command::Set { key: "name".into(), value: "Alice Kim".into() });
    }

    #[test]
    fn parses_korean_value() {
        assert_eq!(
            "set 이름 홍길동".parse::<Command>(),
            Ok(Command::Set { key: "이름".into(), value: "홍길동".into() })
        );
    }

    #[test]
    fn empty_line_is_an_error() {
        assert_eq!("   ".parse::<Command>(), Err(ParseError::Empty));
    }

    #[test]
    fn missing_argument_is_reported() {
        assert_eq!("get".parse::<Command>(), Err(ParseError::MissingArgument("key")));
        assert_eq!("set a".parse::<Command>(), Err(ParseError::MissingArgument("value")));
    }

    #[test]
    fn unknown_command() {
        assert_eq!("fly".parse::<Command>(), Err(ParseError::UnknownCommand("fly".into())));
    }

    #[test]
    fn tokenize_borrows_from_the_line() {
        let line = String::from("set name Alice");
        let req = tokenize(&line).unwrap();
        assert_eq!(req.name, "set");
        assert_eq!(req.arg(0, "key"), Ok("name"));
        assert_eq!(req.arg(5, "x"), Err(ParseError::MissingArgument("x")));
        assert_eq!(longer(req.args[0], req.args[1]), "Alice");
    }

    #[test]
    fn display_round_trips() {
        let cmd = Command::Set { key: "a".into(), value: "b c".into() };
        assert_eq!(cmd.to_string().parse::<Command>(), Ok(cmd));
        assert_eq!(Command::Keys.to_string(), "keys");
    }
}
