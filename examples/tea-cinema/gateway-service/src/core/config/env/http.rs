use std::net::{Ipv4Addr, SocketAddr};

use arcadia_framework::config::{
    BaseConfig, ConfigError, ConfigField, ConfigRegistration, register_as, validate_ip,
    validate_port,
};

use super::super::{
    interface::HttpConfig,
    validators::{cors::origins, http_uri},
};

pub(in crate::core::config) const HTTP_ENV: ConfigRegistration<HttpConfig> =
    register_as("http", load);

fn load(source: &BaseConfig) -> Result<HttpConfig, ConfigError> {
    let host_field = ConfigField::new("HTTP_HOST", "HTTP bind address").with_default("127.0.0.1");
    let host = source.read(&host_field)?;
    let ip = validate_ip(&host_field, &host).or_else(|_| {
        http_uri(&host_field, &host)?;
        Ok::<_, ConfigError>(Ipv4Addr::LOCALHOST.into())
    })?;

    let port_field = ConfigField::new("HTTP_PORT", "HTTP port").with_default("3000");
    let port = validate_port(&port_field, source.parse(&port_field, "expected a port")?)?;

    let cors_field =
        ConfigField::new("HTTP_CORS", "Allowed HTTP origins").with_default("http://localhost:5173");
    let origins =
        origins(&cors_field, source.comma_separated(&cors_field, "expected HTTP origins")?)?;

    Ok(HttpConfig { address: SocketAddr::new(ip, port), origins })
}
