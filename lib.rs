//! RustTestingToolkit: a compact example project for demonstrating Rust QA practices.
//!
//! The crate intentionally has no third-party dependencies so it is easy to build,
//! inspect, and run in a clean environment.

/// Validates a simple project identifier.
///
/// Accepted identifiers:
/// - contain 1 to 64 ASCII characters;
/// - start with an ASCII letter;
/// - contain only ASCII letters, digits, `-`, or `_`.
pub fn validate_project_id(value: &str) -> Result<(), ValidationError> {
    if value.is_empty() {
        return Err(ValidationError::Empty);
    }
    if value.len() > 64 {
        return Err(ValidationError::TooLong { max: 64 });
    }
    let mut chars = value.chars();
    let first = chars.next().expect("non-empty checked above");
    if !first.is_ascii_alphabetic() {
        return Err(ValidationError::InvalidFirstCharacter);
    }
    if !value
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(ValidationError::InvalidCharacter);
    }
    Ok(())
}

/// Errors returned by [`validate_project_id`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    Empty,
    TooLong { max: usize },
    InvalidFirstCharacter,
    InvalidCharacter,
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => write!(f, "project ID must not be empty"),
            Self::TooLong { max } => write!(f, "project ID must be at most {max} bytes"),
            Self::InvalidFirstCharacter => write!(f, "project ID must start with an ASCII letter"),
            Self::InvalidCharacter => {
                write!(f, "project ID may contain only ASCII letters, digits, '-' or '_'")
            }
        }
    }
}

impl std::error::Error for ValidationError {}

/// Parses a strict `key=value` configuration line.
///
/// Blank lines and lines whose first non-whitespace character is `#` are ignored.
/// Keys may contain ASCII letters, digits, `_`, and `-`; values may be empty.
pub fn parse_config_line(line: &str) -> Result<Option<(String, String)>, ConfigError> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return Ok(None);
    }

    let (key, value) = trimmed.split_once('=').ok_or(ConfigError::MissingEquals)?;
    let key = key.trim();
    if key.is_empty() {
        return Err(ConfigError::EmptyKey);
    }
    if !key
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(ConfigError::InvalidKey);
    }
    Ok(Some((key.to_owned(), value.trim().to_owned())))
}

/// Errors returned by [`parse_config_line`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    MissingEquals,
    EmptyKey,
    InvalidKey,
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingEquals => write!(f, "configuration line must contain '='"),
            Self::EmptyKey => write!(f, "configuration key must not be empty"),
            Self::InvalidKey => write!(f, "configuration key contains invalid characters"),
        }
    }
}

impl std::error::Error for ConfigError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_project_ids() {
        for value in ["RustBridgeLab", "project_01", "demo-service"] {
            assert_eq!(validate_project_id(value), Ok(()));
        }
    }

    #[test]
    fn rejects_empty_project_id() {
        assert_eq!(validate_project_id(""), Err(ValidationError::Empty));
    }

    #[test]
    fn rejects_invalid_first_character() {
        assert_eq!(
            validate_project_id("1project"),
            Err(ValidationError::InvalidFirstCharacter)
        );
    }

    #[test]
    fn rejects_spaces_and_non_ascii_characters() {
        assert_eq!(
            validate_project_id("my project"),
            Err(ValidationError::InvalidCharacter)
        );
        assert_eq!(
            validate_project_id("项目"),
            Err(ValidationError::InvalidFirstCharacter)
        );
    }

    #[test]
    fn rejects_ids_longer_than_limit() {
        let value = format!("A{}", "b".repeat(64));
        assert_eq!(
            validate_project_id(&value),
            Err(ValidationError::TooLong { max: 64 })
        );
    }

    #[test]
    fn parses_config_and_ignores_comments() {
        assert_eq!(
            parse_config_line(" timeout_ms = 2500 "),
            Ok(Some(("timeout_ms".into(), "2500".into())))
        );
        assert_eq!(parse_config_line("  # comment"), Ok(None));
        assert_eq!(parse_config_line("   "), Ok(None));
    }

    #[test]
    fn reports_malformed_config() {
        assert_eq!(
            parse_config_line("missing-separator"),
            Err(ConfigError::MissingEquals)
        );
        assert_eq!(parse_config_line("=value"), Err(ConfigError::EmptyKey));
        assert_eq!(parse_config_line("bad.key=value"), Err(ConfigError::InvalidKey));
    }
}
