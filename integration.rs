use rust_testing_toolkit::{parse_config_line, validate_project_id, ConfigError, ValidationError};

#[test]
fn public_api_accepts_a_normal_project_setup() {
    assert_eq!(validate_project_id("payment-node_v2"), Ok(()));
    assert_eq!(
        parse_config_line("network=staging"),
        Ok(Some(("network".to_owned(), "staging".to_owned())))
    );
}

#[test]
fn public_api_returns_actionable_validation_errors() {
    let error = validate_project_id("bad name").unwrap_err();
    assert_eq!(error, ValidationError::InvalidCharacter);
    assert!(error.to_string().contains("ASCII letters"));
}

#[test]
fn public_api_returns_config_errors() {
    assert_eq!(parse_config_line("not-a-pair"), Err(ConfigError::MissingEquals));
}
