use axum::{Router, middleware};
use std::net::SocketAddr;

use crate::{
    core::logger::{Logger, init_global},
    http::HttpPipeline,
    routing::log_request,
};

pub mod container;
mod factory;
mod hooks;
mod injectable;
mod lazy;
mod lifecycle;
mod module_ref;
pub mod request;
mod scope;
mod swagger;

pub use container::{Container, ProviderToken};
pub use factory::ApplicationFactory;
pub use hooks::Lifecycle;
pub use injectable::Injectable;
pub use lazy::Lazy;
pub use module_ref::ModuleRef;
pub use request::{Injected, InjectedToken, RequestContainer, RequestExtension};
pub use scope::Scope;

use lifecycle::{not_found, shutdown};
use tokio::net::TcpListener;

pub struct Application {
    container: Container,
    router: Router,
    documentation: Option<String>,
    _logger: &'static Logger,
}

impl Application {
    pub(super) fn new(container: Container, router: Router) -> Self {
        let logger = init_global("logs").unwrap_or_else(|error| {
            panic!("failed to initialize Arcadia logger: {error}");
        });
        container.initialize();
        tracing::info!(log_kind = "SUCCESS", "Application initialized");
        Self { container, router: router.fallback(not_found), documentation: None, _logger: logger }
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

    pub fn into_router(self) -> Router {
        self.router.layer(middleware::from_fn(log_request))
    }

    pub fn container(&self) -> &Container {
        &self.container
    }

    pub async fn listen(self, address: SocketAddr) -> std::io::Result<()> {
        let listener = TcpListener::bind(address).await?;
        let address = listener.local_addr()?;
        let url = format!("http://{address}");

        tracing::info!(
            log_kind = "SUCCESS", address = %address,
            "Arcadia backend is listening at {url}"
        );
        if let Some(path) = &self.documentation {
            tracing::info!(log_kind = "SUCCESS", "API documentation is available at {url}{path}");
        }

        let container = self.container.clone();
        let service = self.into_router().into_make_service_with_connect_info::<SocketAddr>();
        let server = axum::serve(listener, service);

        let result = server.with_graceful_shutdown(shutdown()).await;
        container.shutdown();
        tracing::info!(log_kind = "SUCCESS", "Application shutdown complete");
        result
    }
}
