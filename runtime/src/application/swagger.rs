use utoipa::openapi::OpenApi;

use super::Application;
use crate::http::swagger::{self, SwaggerOptions};

impl Application {
    pub fn swagger(self, document: OpenApi) -> Self {
        self.swagger_with(document, SwaggerOptions::default())
            .expect("default Swagger UI assets must be available")
    }

    pub fn swagger_with(
        mut self, document: OpenApi, options: SwaggerOptions,
    ) -> std::io::Result<Self> {
        let (router, path) = swagger::router(document, options)?;
        self.router = self.router.merge(router);
        self.documentation = path;
        Ok(self)
    }
}
