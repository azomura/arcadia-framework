use arcadia_framework::config::{ConfigError, ConfigField, ConfigValues, ProjectPaths};

pub(super) const HTTP_ADDR: ConfigField =
    ConfigField::new("HTTP_ADDR", "Gateway HTTP listener").with_default("127.0.0.1:3000");
pub(super) const MOVIE_GRPC_ADDR: ConfigField =
    ConfigField::new("MOVIE_GRPC_ADDR", "Movie gRPC listener").with_default("127.0.0.1:50051");
pub(super) const MOVIE_GRPC_URL: ConfigField =
    ConfigField::new("MOVIE_GRPC_URL", "Movie gRPC endpoint")
        .with_default("http://127.0.0.1:50051");

pub(super) fn load() -> Result<ConfigValues, ConfigError> {
    ConfigValues::new(std::env::vars_os()).with_files(ProjectPaths::discover().env_files())
}
