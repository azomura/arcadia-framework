use super::super::{ConfigError, ConfigField};

pub fn validate_port(field: &ConfigField, value: u32) -> Result<u16, ConfigError> {
    (value <= u16::MAX as u32)
        .then_some(value as u16)
        .ok_or_else(|| ConfigError::new(field.name, "expected a port between 0 and 65535"))
}

pub fn parse_port(field: &ConfigField, value: &str) -> Result<u16, ConfigError> {
    if value.is_empty() || !value.bytes().all(|digit| digit.is_ascii_digit()) {
        return Err(ConfigError::new(field.name, "expected a port as a decimal integer"));
    }
    let value = value
        .parse::<u32>()
        .map_err(|_| ConfigError::new(field.name, "expected a port between 0 and 65535"))?;
    validate_port(field, value)
}
