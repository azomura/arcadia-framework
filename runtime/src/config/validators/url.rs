use axum::http::Uri;

use super::super::{ConfigError, ConfigField};

pub fn validate_url(field: &ConfigField, value: Option<&str>) -> Result<(), ConfigError> {
    let Some(value) = value else { return Ok(()) };
    super::super::validate_text(field, value)?;
    (value.starts_with("http://") || value.starts_with("https://"))
        .then_some(())
        .ok_or_else(|| ConfigError::new(field.name, "expected an HTTP(S) URL"))
}

/// Validate an HTTP(S) transport endpoint without credentials, an RPC path, or a query.
pub fn validate_grpc_url(field: &ConfigField, value: &str) -> Result<String, ConfigError> {
    let error = || {
        ConfigError::new(
            field.name,
            "expected an HTTP(S) gRPC endpoint without credentials, path, or query",
        )
    };
    let uri = value.parse::<Uri>().map_err(|_| error())?;
    let authority = uri.authority().ok_or_else(&error)?;
    let host = authority.host();
    let port = authority.as_str().strip_prefix(host).ok_or_else(&error)?;

    if !matches!(uri.scheme_str(), Some("http" | "https"))
        || host.is_empty()
        || authority.as_str().contains('@')
        || !(port.is_empty() || uri.port_u16().is_some())
        || uri.path() != "/"
        || uri.query().is_some()
        || value.contains('#')
    {
        return Err(error());
    }

    Ok(value.to_owned())
}
