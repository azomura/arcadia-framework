pub(super) mod cors;
pub(super) mod validation_pipe;

use arcadia_framework::config::{ConfigError, ConfigField};
use axum::http::Uri;

pub(super) fn http_uri(field: &ConfigField, value: &str) -> Result<Uri, ConfigError> {
    let error = || ConfigError::new(field.name, "expected an HTTP URI");
    let uri = value.parse::<Uri>().map_err(|_| error())?;
    if !matches!(uri.scheme_str(), Some("http" | "https")) || uri.host().is_none() {
        return Err(error());
    }
    Ok(uri)
}
