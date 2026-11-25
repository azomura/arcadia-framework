use std::net::SocketAddr;

use arcadia_framework::config::{
    BaseConfig, ConfigError, ConfigField, ConfigSection, validate_ip, validate_port,
};

use super::{env, interface::MovieConfig};

impl ConfigSection for MovieConfig {
    type Source = BaseConfig;
    const FIELDS: &'static [ConfigField] = &[env::GRPC_HOST, env::GRPC_PORT];

    fn build(source: &BaseConfig) -> Result<Self, ConfigError> {
        let host = validate_ip(&env::GRPC_HOST, &source.read(&env::GRPC_HOST)?)?;
        let port =
            validate_port(&env::GRPC_PORT, source.parse(&env::GRPC_PORT, "expected a port")?)?;
        Ok(Self { address: SocketAddr::new(host, port) })
    }
}
