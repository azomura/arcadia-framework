use std::net::SocketAddr;

use axum::http::HeaderValue;
use tonic::transport::Endpoint;

pub struct GatewayConfig {
    pub address: SocketAddr,
    pub movie_endpoint: Endpoint,
    pub(super) origins: Vec<HeaderValue>,
}

pub(super) struct HttpConfig {
    pub address: SocketAddr,
    pub origins: Vec<HeaderValue>,
}

pub struct PassportConfig {
    pub secret_key: String,
}
