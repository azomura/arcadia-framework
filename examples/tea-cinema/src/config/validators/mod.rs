use std::net::SocketAddr;

use arcadia_framework::config::{ConfigError, ConfigField, ConfigValues};
use tonic::transport::Endpoint;

use super::{env, interface::Config};

pub(super) fn parse(values: &ConfigValues) -> Result<Config, ConfigError> {
    Ok(Config {
        http_addr: socket(values, &env::HTTP_ADDR)?,
        movie_grpc_addr: socket(values, &env::MOVIE_GRPC_ADDR)?,
        movie_grpc_endpoint: Endpoint::from_shared(values.read(&env::MOVIE_GRPC_URL)?)
            .map_err(|_| ConfigError::new(env::MOVIE_GRPC_URL.name, "expected a gRPC URI"))?,
    })
}

fn socket(values: &ConfigValues, field: &ConfigField) -> Result<SocketAddr, ConfigError> {
    values.read(field)?.parse().map_err(|_| ConfigError::new(field.name, "expected IP:port"))
}
