use arcadia_framework::config::{ConfigError, ConfigField, validate_non_empty_list};
use axum::http::HeaderValue;

use super::http_uri;
use tower_http::cors::{AllowHeaders, AllowMethods, CorsLayer};

use super::super::GatewayConfig;

pub fn get_cors_config(config: &GatewayConfig) -> CorsLayer {
    CorsLayer::new()
        .allow_origin(config.origins.clone())
        .allow_credentials(true)
        .allow_methods(AllowMethods::mirror_request())
        .allow_headers(AllowHeaders::mirror_request())
}

pub(in crate::core::config) fn origins(
    field: &ConfigField, values: Vec<String>,
) -> Result<Vec<HeaderValue>, ConfigError> {
    validate_non_empty_list(field, &values)?;
    values
        .into_iter()
        .map(|value| {
            let uri = http_uri(field, &value)?;
            let (Some(scheme), Some(authority)) = (uri.scheme_str(), uri.authority()) else {
                return Err(ConfigError::new(field.name, "expected an origin"));
            };
            if uri.path() != "/" || uri.query().is_some() || authority.as_str().contains('@') {
                return Err(ConfigError::new(field.name, "expected an origin without a path"));
            }
            format!("{scheme}://{authority}")
                .parse()
                .map_err(|_| ConfigError::new(field.name, "invalid origin"))
        })
        .collect()
}
