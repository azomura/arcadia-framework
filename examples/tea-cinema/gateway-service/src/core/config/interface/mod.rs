use std::net::SocketAddr;

use axum::http::HeaderValue;
use tonic::transport::Endpoint;

pub struct GatewayConfig {
    pub address: SocketAddr,
    pub movie_endpoint: Endpoint,
    pub(super) origins: Vec<HeaderValue>,
}
