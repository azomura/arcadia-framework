pub(super) mod cors;
pub(super) mod passport;
pub(super) mod validation_pipe;

use std::net::SocketAddr;

use arcadia_framework::config::{
    BaseConfig, ConfigError, ConfigField, ConfigSection, validate_ip, validate_non_empty_list,
    validate_port,
};
use axum::http::{HeaderValue, Uri};
use tonic::transport::Endpoint;

use super::{env, interface::GatewayConfig};

impl ConfigSection for GatewayConfig {
    type Source = BaseConfig;
    const FIELDS: &'static [ConfigField] =
        &[env::HTTP_HOST, env::HTTP_PORT, env::HTTP_CORS, env::MOVIE_GRPC_URL];

    fn build(source: &BaseConfig) -> Result<Self, ConfigError> {
        let host = source.read(&env::HTTP_HOST)?;
        let ip = validate_ip(&env::HTTP_HOST, &host).or_else(|_| {
            let _ = http_uri(&env::HTTP_HOST, &host)?;
            Ok::<_, ConfigError>(std::net::Ipv4Addr::LOCALHOST.into())
        })?;
        let port =
            validate_port(&env::HTTP_PORT, source.parse(&env::HTTP_PORT, "expected a port")?)?;
        let endpoint = source.read(&env::MOVIE_GRPC_URL)?;
        let endpoint =
            if endpoint.contains("://") { endpoint } else { format!("http://{endpoint}") };
        let _ = http_uri(&env::MOVIE_GRPC_URL, &endpoint)?;
        let movie_endpoint = Endpoint::from_shared(endpoint)
            .map_err(|_| ConfigError::new(env::MOVIE_GRPC_URL.name, "invalid gRPC endpoint"))?;

        let origins = source.comma_separated::<String>(&env::HTTP_CORS, "expected HTTP origins")?;
        validate_non_empty_list(&env::HTTP_CORS, &origins)?;
        let origins = origins
            .into_iter()
            .map(|value| {
                let origin = http_uri(&env::HTTP_CORS, &value)?;
                if origin.path() != "/"
                    || origin.query().is_some()
                    || origin.authority().is_some_and(|authority| authority.as_str().contains('@'))
                {
                    return Err(ConfigError::new(
                        env::HTTP_CORS.name,
                        "expected an origin without a path",
                    ));
                }
                format!("{}://{}", origin.scheme_str().unwrap(), origin.authority().unwrap())
                    .parse::<HeaderValue>()
                    .map_err(|_| ConfigError::new(env::HTTP_CORS.name, "invalid origin"))
            })
            .collect::<Result<_, _>>()?;

        Ok(Self { address: SocketAddr::new(ip, port), movie_endpoint, origins })
    }
}

fn http_uri(field: &ConfigField, value: &str) -> Result<Uri, ConfigError> {
    let error = || ConfigError::new(field.name, "expected an HTTP URI");
    let uri = value.parse::<Uri>().map_err(|_| error())?;
    if !matches!(uri.scheme_str(), Some("http" | "https")) || uri.host().is_none() {
        return Err(error());
    }
    Ok(uri)
}
