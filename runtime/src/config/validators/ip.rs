use std::net::IpAddr;

use super::super::{ConfigError, ConfigField};
use super::text::looks_like_scalar;

pub fn validate_ip(field: &ConfigField, value: &str) -> Result<IpAddr, ConfigError> {
    if looks_like_scalar(value) {
        return Err(ConfigError::new(
            field.name,
            "expected IP address text, found a boolean or number",
        ));
    }
    value.parse().map_err(|_| ConfigError::new(field.name, "expected an IPv4 or IPv6 address"))
}
