use std::net::{Ipv4Addr, SocketAddr};

use arcadia_framework::config::{
    BaseConfig, ConfigError, ConfigField, ConfigRegistration, register_as, validate_ip,
    validate_port,
};

use super::super::{
    interface::HttpConfig,
    validators::{cors::origins, http_uri},
};

const HTTP_HOST: ConfigField =
    ConfigField::new("HTTP_HOST", "HTTP bind address").with_default("127.0.0.1");
const HTTP_PORT: ConfigField = ConfigField::new("HTTP_PORT", "HTTP port").with_default("3000");
const HTTP_CORS: ConfigField =
    ConfigField::new("HTTP_CORS", "Allowed HTTP origins").with_default("http://localhost:5173");

pub(in crate::core::config) const HTTP_ENV: ConfigRegistration<HttpConfig> =
    register_as("http", load);

fn load(source: &BaseConfig) -> Result<HttpConfig, ConfigError> {
    let host = source.read(&HTTP_HOST)?;
    let ip = validate_ip(&HTTP_HOST, &host).or_else(|_| {
        http_uri(&HTTP_HOST, &host)?;
        Ok::<_, ConfigError>(Ipv4Addr::LOCALHOST.into())
    })?;
    let port = validate_port(&HTTP_PORT, source.parse(&HTTP_PORT, "expected a port")?)?;
    let origins =
        origins(&HTTP_CORS, source.comma_separated(&HTTP_CORS, "expected HTTP origins")?)?;

    Ok(HttpConfig { address: SocketAddr::new(ip, port), origins })
}
