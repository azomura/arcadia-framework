use std::{future::Future, io, net::SocketAddr};

use tokio::net::TcpListener;
use tonic::{
    service::Routes,
    transport::{Server, server::TcpIncoming},
};

use super::{ApplicationBuilder, Container, lifecycle::shutdown};
use crate::Module;

/// Defines the gRPC routes served by an application's root module.
pub trait GrpcModule: Module {
    fn grpc_routes(container: &Container) -> Routes;
}

impl<M: GrpcModule> ApplicationBuilder<M> {
    /// Bootstraps the module and serves gRPC until Ctrl+C.
    pub async fn listen_grpc(self, address: SocketAddr) -> io::Result<()> {
        self.run_grpc(TcpListener::bind(address), shutdown()).await
    }

    /// Serves gRPC on an existing listener until the shutdown future completes.
    pub async fn serve_grpc(
        self, listener: TcpListener, shutdown: impl Future<Output = ()>,
    ) -> io::Result<()> {
        self.run_grpc(std::future::ready(Ok(listener)), shutdown).await
    }

    async fn run_grpc(
        self, listener: impl Future<Output = io::Result<TcpListener>>,
        shutdown: impl Future<Output = ()>,
    ) -> io::Result<()> {
        self.build()
            .await?
            .with_shutdown(async move |app| {
                let listener = listener.await?;
                let address = listener.local_addr()?;
                let routes = M::grpc_routes(app.container());
                tracing::info!(%address, "Arcadia gRPC server is listening");

                Server::builder()
                    .add_routes(routes)
                    .serve_with_incoming_shutdown(TcpIncoming::from(listener), shutdown)
                    .await
                    .map_err(io::Error::other)
            })
            .await
    }
}
