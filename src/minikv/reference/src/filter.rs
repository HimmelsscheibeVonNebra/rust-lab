use crate::error::ParseError;

/// `scan` 명령의 조건식. 자기 자신을 품으므로 Box가 필요하다 (12주차).
#[derive(Debug, Clone, PartialEq)]
pub enum Filter {
    All,
    Prefix(String),
    Contains(String),
    Not(Box<Filter>),
    And(Box<Filter>, Box<Filter>),
}

impl Filter {
    pub fn matches(&self, key: &str, value: &str) -> bool {
        match self {
            Filter::All => true,
            Filter::Prefix(p) => key.starts_with(p.as_str()),
            Filter::Contains(s) => value.contains(s.as_str()),
            Filter::Not(inner) => !inner.matches(key, value),
            Filter::And(a, b) => a.matches(key, value) && b.matches(key, value),
        }
    }

    /// "prefix:user and not contains:tmp"
    pub fn parse(expr: &str) -> Result<Filter, ParseError> {
        let expr = expr.trim();
        if expr.is_empty() {
            return Ok(Filter::All);
        }
        if let Some((left, right)) = expr.split_once(" and ") {
            return Ok(Filter::And(Box::new(Filter::parse(left)?), Box::new(Filter::parse(right)?)));
        }
        if let Some(rest) = expr.strip_prefix("not ") {
            return Ok(Filter::Not(Box::new(Filter::parse(rest)?)));
        }
        if let Some(p) = expr.strip_prefix("prefix:") {
            return Ok(Filter::Prefix(p.to_string()));
        }
        if let Some(s) = expr.strip_prefix("contains:") {
            return Ok(Filter::Contains(s.to_string()));
        }
        Err(ParseError::BadFilter(expr.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_filter() {
        let f = Filter::parse("prefix:user and not contains:tmp").unwrap();
        assert_eq!(
            f,
            Filter::And(
                Box::new(Filter::Prefix("user".into())),
                Box::new(Filter::Not(Box::new(Filter::Contains("tmp".into()))))
            )
        );
        assert!(f.matches("user:1", "alice"));
        assert!(!f.matches("user:2", "tmp-data"));
        assert!(!f.matches("cfg", "alice"));
        assert!(Filter::parse("size>3").is_err());
    }
}
