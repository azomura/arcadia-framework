use std::net::SocketAddr;

use arcadia_framework::config::{
    BaseConfig, ConfigError, ConfigField, ConfigRegistration, parse_port, register_as, validate_ip,
};

use super::super::{interface::HttpConfig, validators::cors::origins};

pub(in crate::core::config) const HTTP_ENV: ConfigRegistration<HttpConfig> =
    register_as("http", load);

fn load(source: &BaseConfig) -> Result<HttpConfig, ConfigError> {
    let host_field = ConfigField::new("HTTP_HOST", "HTTP bind address").with_default("127.0.0.1");
    let ip = source.read_with(&host_field, validate_ip)?;

    let port_field = ConfigField::new("HTTP_PORT", "HTTP port").with_default("3000");
    let port = source.read_with(&port_field, parse_port)?;

    let cors_field =
        ConfigField::new("HTTP_CORS", "Allowed HTTP origins").with_default("http://localhost:5173");
    let origins =
        origins(&cors_field, source.comma_separated(&cors_field, "expected HTTP origins")?)?;

    Ok(HttpConfig { address: SocketAddr::new(ip, port), origins })
}
