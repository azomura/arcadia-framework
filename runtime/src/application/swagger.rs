use axum::Router;
use utoipa::openapi::OpenApi;

use super::Application;
use crate::http::swagger::{self, SwaggerOptions};

impl Application {
    pub fn swagger(self, document: OpenApi) -> Self {
        self.swagger_with(document, SwaggerOptions::default())
            .expect("default Swagger UI assets must be available")
    }

    pub fn swagger_with(self, document: OpenApi, options: SwaggerOptions) -> std::io::Result<Self> {
        let (router, path) = swagger::router(document, options)?;
        Ok(self.mount_swagger(router, path))
    }

    pub(super) fn mount_swagger(mut self, router: Router, path: Option<String>) -> Self {
        self.router = self.router.merge(router);
        self.documentation = path;
        self
    }
}
