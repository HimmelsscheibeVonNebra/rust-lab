//! 6주차 2.2 -- 명령 모듈.
#[derive(Debug, PartialEq)]
pub enum Command {
    Set { key: String, value: String },
    Get(String),
    Del(String),
    Strlen(String),
    Keys,
    Help,
    Quit,
    Unknown(String),
}

pub fn parse(line: &str) -> Command {
    let mut words = line.split_whitespace();
    let Some(name) = words.next() else {
        return Command::Unknown(String::new());
    };
    // 인자 하나를 받는 명령들이 같이 쓰는 도우미 (이 모듈 안에서만 보인다)
    let one = |make: fn(String) -> Command, arg: Option<&str>| match arg {
        Some(key) => make(key.to_string()),
        None => Command::Unknown(line.trim().to_string()),
    };
    match name {
        "set" => {
            let (Some(key), Some(value)) = (words.next(), words.next()) else {
                return Command::Unknown(line.trim().to_string());
            };
            Command::Set { key: key.to_string(), value: value.to_string() }
        }
        "get" => one(Command::Get, words.next()),
        "del" => one(Command::Del, words.next()),
        "strlen" => one(Command::Strlen, words.next()),
        "keys" => Command::Keys,
        "help" => Command::Help,
        "quit" => Command::Quit,
        other => Command::Unknown(other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_set() {
        assert_eq!(
            parse("set name Alice"),
            Command::Set { key: "name".to_string(), value: "Alice".to_string() }
        );
    }

    #[test]
    fn missing_argument_is_unknown() {
        assert_eq!(parse("get"), Command::Unknown("get".to_string()));
        assert_eq!(parse("set x"), Command::Unknown("set x".to_string()));
    }
}
