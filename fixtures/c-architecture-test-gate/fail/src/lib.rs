//! Architecture-gate fixture (failing side): the same parser plus a production
//! helper that panics via `.expect(..)` when a setting is missing.

use std::fmt;

/// Why a `key=value` line could not be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// The line has no `=` separator.
    MissingSeparator,
    /// The key is empty.
    EmptyKey,
    /// The value is not a valid `u16`.
    InvalidNumber,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            ParseError::MissingSeparator => "missing '=' separator",
            ParseError::EmptyKey => "empty key",
            ParseError::InvalidNumber => "invalid number",
        };
        f.write_str(msg)
    }
}

impl std::error::Error for ParseError {}

/// Parses `key=value` where `value` is a `u16`.
pub fn parse_setting(line: &str) -> Result<(String, u16), ParseError> {
    let (key, value) = line.split_once('=').ok_or(ParseError::MissingSeparator)?;
    let key = key.trim();
    if key.is_empty() {
        return Err(ParseError::EmptyKey);
    }
    let value = value
        .trim()
        .parse::<u16>()
        .map_err(|_| ParseError::InvalidNumber)?;
    Ok((key.to_string(), value))
}

/// Returns the value for `key`, or `default` if it is absent or invalid.
pub fn lookup_or(lines: &[&str], key: &str, default: u16) -> u16 {
    lines
        .iter()
        .filter_map(|line| parse_setting(line).ok())
        .find(|(k, _)| k == key)
        .map(|(_, v)| v)
        .unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_line() {
        assert_eq!(
            parse_setting(" port = 8080 "),
            Ok(("port".to_string(), 8080))
        );
    }

    #[test]
    fn lookup_falls_back_to_default() {
        assert_eq!(lookup_or(&["a=1", "b=x"], "b", 5), 5);
        assert_eq!(lookup_or(&["a=1"], "a", 5), 1);
    }
}

/// Returns the value for `key`, panicking if it is absent or invalid.
///
/// Violates the architecture gate: production code must report errors, not panic.
pub fn require_setting(lines: &[&str], key: &str) -> u16 {
    lines
        .iter()
        .filter_map(|line| parse_setting(line).ok())
        .find(|(k, _)| k == key)
        .map(|(_, v)| v)
        .expect("setting must exist")
}
