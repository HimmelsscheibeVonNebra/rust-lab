//! 7주차 2.2 -- 파서가 Result 를 돌려준다. Unknown variant 가 사라졌다.
use crate::error::KvError;

#[derive(Debug, PartialEq)]
pub enum Command {
    Set { key: String, value: String },
    Get(String),
    Del(String),
    Keys,
    Save(String),
    Load(String),
    Help,
    Quit,
}

/// 다음 낱말을 꺼낸다. 없으면 MissingArgument.
fn arg<'a>(
    words: &mut impl Iterator<Item = &'a str>,
    command: &'static str,
    usage: &'static str,
) -> Result<String, KvError> {
    match words.next() {
        Some(word) => Ok(word.to_string()),
        None => Err(KvError::MissingArgument { command, usage }),
    }
}

pub fn parse(line: &str) -> Result<Command, KvError> {
    let mut words = line.split_whitespace();
    let name = words.next().ok_or(KvError::Empty)?; // Option -> Result
    let command = match name {
        "set" => Command::Set {
            key: arg(&mut words, "set", "set <key> <value>")?,
            value: arg(&mut words, "set", "set <key> <value>")?,
        },
        "get" => Command::Get(arg(&mut words, "get", "get <key>")?),
        "del" => Command::Del(arg(&mut words, "del", "del <key>")?),
        "keys" => Command::Keys,
        "save" => Command::Save(arg(&mut words, "save", "save <file>")?),
        "load" => Command::Load(arg(&mut words, "load", "load <file>")?),
        "help" => Command::Help,
        "quit" => Command::Quit,
        other => return Err(KvError::UnknownCommand(other.to_string())),
    };
    Ok(command)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_set() {
        let command = parse("set name Alice").unwrap();
        assert_eq!(command, Command::Set { key: "name".to_string(), value: "Alice".to_string() });
    }

    #[test]
    fn empty_line() {
        assert!(matches!(parse("   "), Err(KvError::Empty)));
    }

    #[test]
    fn missing_argument_names_the_command() {
        match parse("set x") {
            Err(KvError::MissingArgument { command, .. }) => assert_eq!(command, "set"),
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn unknown_command_message() {
        let err = parse("fly away").unwrap_err();
        assert_eq!(err.to_string(), "unknown command: fly");
    }
}
