use axum::Router;

use super::Application;
use crate::http::{HttpPipeline, request_metadata::RequestMetadataOptions};

type RouterMiddleware = Box<dyn FnOnce(Router) -> Router + Send>;

/// Configure request metadata, the HTTP pipeline, and router layers as one unit.
#[derive(Default)]
pub struct MiddlewareOptions {
    request_metadata: Option<RequestMetadataOptions>,
    pipeline: Option<HttpPipeline>,
    router_layers: Vec<RouterMiddleware>,
}

impl MiddlewareOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn request_metadata(mut self, options: RequestMetadataOptions) -> Self {
        self.request_metadata = Some(options);
        self
    }

    pub fn pipeline(mut self, pipeline: HttpPipeline) -> Self {
        self.pipeline = Some(pipeline);
        self
    }

    pub fn configure_router(
        mut self, configure: impl FnOnce(Router) -> Router + Send + 'static,
    ) -> Self {
        self.router_layers.push(Box::new(configure));
        self
    }
}

impl Application {
    /// Apply the pipeline first, then wrap it with router layers in registration order.
    pub fn middleware(mut self, options: MiddlewareOptions) -> Self {
        if let Some(metadata) = options.request_metadata {
            self = self.request_metadata(metadata);
        }
        if let Some(pipeline) = options.pipeline {
            self = self.pipeline(pipeline);
        }
        for configure in options.router_layers {
            self = self.configure_router(configure);
        }

        self
    }
}
