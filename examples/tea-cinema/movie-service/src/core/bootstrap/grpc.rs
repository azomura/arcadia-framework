use std::net::SocketAddr;

use tea_cinema::contracts::movie::movie_service_server::MovieServiceServer;
use tonic::transport::Server;

use crate::modules::movie::MovieController;

pub async fn serve(
    address: SocketAddr, controller: MovieController,
) -> Result<(), tonic::transport::Error> {
    Server::builder()
        .add_service(MovieServiceServer::new(controller))
        .serve_with_shutdown(address, async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
}
