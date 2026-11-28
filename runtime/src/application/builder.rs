use std::{io, net::SocketAddr};

use utoipa::openapi::OpenApi;

use super::{Application, ApplicationFactory, MiddlewareOptions};
use crate::{
    Module,
    http::{response::ResponseFormatting, swagger::SwaggerOptions},
};

/// Configure an application before starting its modules.
pub struct ApplicationBuilder<M> {
    module: M,
    middleware: MiddlewareOptions,
    response_formatting: ResponseFormatting,
    swagger: Option<(OpenApi, SwaggerOptions)>,
}

impl<M: Module> ApplicationBuilder<M> {
    pub(super) fn new(module: M) -> Self {
        Self {
            module,
            middleware: MiddlewareOptions::default(),
            response_formatting: ResponseFormatting::default(),
            swagger: None,
        }
    }

    pub fn middleware(mut self, options: MiddlewareOptions) -> Self {
        self.middleware = options;
        self
    }

    pub fn response_formatting(mut self, options: ResponseFormatting) -> Self {
        self.response_formatting = options;
        self
    }

    pub fn swagger_with(mut self, document: OpenApi, options: SwaggerOptions) -> Self {
        self.swagger = Some((document, options));
        self
    }

    pub async fn build(self) -> io::Result<Application> {
        let swagger = self
            .swagger
            .map(|(document, options)| crate::http::swagger::router(document, options))
            .transpose()?;
        let mut app = ApplicationFactory::bootstrap(self.module).await?;
        if let Some((router, path)) = swagger {
            app = app.mount_swagger(router, path);
        }
        Ok(app.middleware(self.middleware).response_formatting(self.response_formatting))
    }

    pub async fn listen(self, address: SocketAddr) -> io::Result<()> {
        self.build().await?.listen(address).await
    }
}
