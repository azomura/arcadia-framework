use std::net::SocketAddr;

use tonic::transport::Endpoint;

pub struct Config {
    pub http_addr: SocketAddr,
    pub movie_grpc_addr: SocketAddr,
    pub movie_grpc_endpoint: Endpoint,
}
