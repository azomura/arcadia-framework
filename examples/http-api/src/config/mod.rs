mod middleware;
mod response;
mod swagger;

use std::net::SocketAddr;

use arcadia_framework::config::{BaseConfig, ConfigError, ConfigField, validate_port};
pub use middleware::request_metadata;
pub use response::{ErrorEnvelope, SuccessEnvelope, response_formatting};
pub use swagger::swagger;

pub fn listen_address() -> Result<SocketAddr, ConfigError> {
    let source = BaseConfig::from_layered_env(".")?;
    let field = ConfigField::new("HTTP_PORT", "HTTP port").with_default("3100");
    let port = validate_port(&field, source.parse(&field, "expected a port")?)?;
    Ok(SocketAddr::from(([127, 0, 0, 1], port)))
}
