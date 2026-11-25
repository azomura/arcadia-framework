use arcadia_framework::config::{
    BaseConfig, ConfigError, ConfigField, ConfigRegistration, register_as,
};
use tonic::transport::Endpoint;

use super::super::validators::http_uri;

const MOVIE_GRPC_URL: ConfigField = ConfigField::new("MOVIE_GRPC_URL", "Movie gRPC endpoint")
    .with_default("http://127.0.0.1:50051");

pub(in crate::core::config) const MOVIE_ENV: ConfigRegistration<Endpoint> =
    register_as("movie", load);

fn load(source: &BaseConfig) -> Result<Endpoint, ConfigError> {
    let endpoint = source.read(&MOVIE_GRPC_URL)?;
    let endpoint = if endpoint.contains("://") { endpoint } else { format!("http://{endpoint}") };
    http_uri(&MOVIE_GRPC_URL, &endpoint)?;
    Endpoint::from_shared(endpoint)
        .map_err(|_| ConfigError::new(MOVIE_GRPC_URL.name, "invalid gRPC endpoint"))
}
