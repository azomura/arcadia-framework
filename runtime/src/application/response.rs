use std::sync::Arc;

use axum::{Router, middleware};

use super::Application;
use crate::{
    http::{
        request_metadata::RequestMetadataOptions,
        response::{self as response_layer, ResponseFormatting},
    },
    routing::log_request,
};

impl Application {
    pub fn request_metadata(mut self, options: RequestMetadataOptions) -> Self {
        self.response_layer.metadata = options;
        self
    }

    pub fn response_formatting(mut self, options: ResponseFormatting) -> Self {
        self.response_layer.formatting = options;
        self
    }

    pub fn into_router(self) -> Router {
        self.router
            .layer(middleware::from_fn_with_state(
                Arc::new(self.response_layer),
                response_layer::execute,
            ))
            .layer(middleware::from_fn(log_request))
    }
}
