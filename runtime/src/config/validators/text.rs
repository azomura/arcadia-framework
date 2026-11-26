use super::super::{ConfigError, ConfigField};

pub fn validate_text(field: &ConfigField, value: &str) -> Result<(), ConfigError> {
    validate_non_empty_text(field, value)?;
    if looks_like_scalar(value) {
        return Err(ConfigError::new(field.name, "expected text, found a boolean or number"));
    }
    Ok(())
}

pub(super) fn looks_like_scalar(value: &str) -> bool {
    let value = value.trim();
    value.eq_ignore_ascii_case("true")
        || value.eq_ignore_ascii_case("false")
        || value.parse::<f64>().is_ok()
}

/// Validate an opaque string, such as a token, regardless of its spelling.
pub fn validate_non_empty_text(field: &ConfigField, value: &str) -> Result<(), ConfigError> {
    if value.trim().is_empty() {
        return Err(ConfigError::new(field.name, "must not be empty"));
    }

    Ok(())
}
