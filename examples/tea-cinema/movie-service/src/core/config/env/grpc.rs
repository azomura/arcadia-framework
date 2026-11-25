use std::net::SocketAddr;

use arcadia_framework::config::{
    BaseConfig, ConfigError, ConfigField, ConfigRegistration, register_as,
};

use super::super::{interface::MovieConfig, validators};

const GRPC_HOST: ConfigField =
    ConfigField::new("GRPC_HOST", "gRPC bind IP").with_default("127.0.0.1");
const GRPC_PORT: ConfigField = ConfigField::new("GRPC_PORT", "gRPC port").with_default("50051");

pub(in crate::core::config) const GRPC_ENV: ConfigRegistration<MovieConfig> =
    register_as("grpc", load);

fn load(source: &BaseConfig) -> Result<MovieConfig, ConfigError> {
    let host = validators::host(&GRPC_HOST, &source.read(&GRPC_HOST)?)?;
    let port = validators::port(&GRPC_PORT, source.parse(&GRPC_PORT, "expected a port")?)?;

    Ok(MovieConfig { address: SocketAddr::new(host, port) })
}
