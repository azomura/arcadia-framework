use axum::{Router, serve::ListenerExt};
use std::net::SocketAddr;

use crate::{
    core::logger::{Logger, init_global},
    http::{HttpPipeline, response::ResponseLayer},
    routing::ShutdownTask,
};

mod builder;
pub mod container;
mod factory;
#[cfg(feature = "grpc")]
pub(crate) mod grpc;
mod hooks;
mod injectable;
mod lazy;
mod lifecycle;
mod middleware;
mod module_ref;
pub mod request;
mod response;
mod scope;
mod startup;
mod swagger;

pub use builder::ApplicationBuilder;
pub use container::{Container, ProviderToken};
pub use factory::ApplicationFactory;
pub use hooks::Lifecycle;
pub use injectable::Injectable;
pub use lazy::Lazy;
pub use middleware::MiddlewareOptions;
pub use module_ref::ModuleRef;
pub use request::{Injected, InjectedToken, RequestContainer, RequestExtension};
pub use scope::Scope;

use lifecycle::{not_found, shutdown};
use tokio::net::TcpListener;

pub struct Application {
    container: Container,
    router: Router,
    documentation: Option<String>,
    response_layer: ResponseLayer,
    shutdown_tasks: Vec<ShutdownTask>,
    _logger: &'static Logger,
}

impl Application {
    pub(super) fn new(container: Container, router: Router) -> Self {
        let logger = init_global("logs").unwrap_or_else(|error| {
            panic!("failed to initialize Arcadia logger: {error}");
        });
        container.initialize();
        tracing::info!(log_kind = "SUCCESS", "Application initialized");
        Self {
            container,
            router: router.fallback(not_found),
            documentation: None,
            response_layer: ResponseLayer::default(),
            shutdown_tasks: Vec::new(),
            _logger: logger,
        }
    }

    pub fn documentation(mut self, enabled: bool) -> Self {
        self.documentation = enabled.then(|| String::from("/docs/"));
        self
    }

    pub fn pipeline(mut self, pipeline: HttpPipeline) -> Self {
        self.router = pipeline.apply(self.router);
        self
    }

    pub fn configure_router(mut self, configure: impl FnOnce(Router) -> Router) -> Self {
        self.router = configure(self.router);
        self
    }

    pub fn container(&self) -> &Container {
        &self.container
    }

    pub async fn listen(self, address: SocketAddr) -> std::io::Result<()> {
        self.with_shutdown(async move |app| app.serve(address).await).await
    }

    async fn with_shutdown(
        mut self, serve: impl AsyncFnOnce(Self) -> std::io::Result<()>,
    ) -> std::io::Result<()> {
        let container = self.container.clone();
        let shutdown_tasks = std::mem::take(&mut self.shutdown_tasks);
        let result = serve(self).await;
        container.shutdown();
        for task in shutdown_tasks.into_iter().rev() {
            task().await;
        }
        tracing::info!(log_kind = "SUCCESS", "Application shutdown complete");
        result
    }

    async fn serve(self, address: SocketAddr) -> std::io::Result<()> {
        let listener = TcpListener::bind(address).await?;
        let address = listener.local_addr()?;
        let url = format!("http://{address}");

        tracing::info!(address = %address, "Arcadia backend is listening at {url}");
        if let Some(path) = &self.documentation {
            tracing::info!("API documentation is available at {url}{path}");
        }

        let service = self.into_router().into_make_service_with_connect_info::<SocketAddr>();
        let server = axum::serve(
            listener.tap_io(|stream| {
                if let Err(error) = stream.set_nodelay(true) {
                    tracing::debug!(%error, "Could not set TCP_NODELAY for the HTTP connection");
                }
            }),
            service,
        );

        server.with_graceful_shutdown(shutdown()).await
    }
}
