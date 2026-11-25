pub mod core;
mod modules;
mod shared;

use arcadia_framework::{
    ApplicationFactory, Module,
    http::{HttpPipeline, swagger::SwaggerOptions},
};

use core::{
    AppModule,
    config::{GatewayConfig, get_cors_config},
};
use shared::middleware::request_id::RequestIdMiddleware;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = GatewayConfig::from_env()?;
    let cors = get_cors_config(&config);
    let mut document = AppModule::openapi();
    document.info.title = String::from("TeaCinema API");
    document.info.version = env!("CARGO_PKG_VERSION").into();

    let swagger = SwaggerOptions {
        custom_site_title: "TeaCinema API".into(),
        custom_css: ".swagger-ui .topbar { background: #172841; }".into(),
        swagger_options: [
            ("docExpansion".into(), "list".into()),
            ("displayOperationId".into(), true.into()),
        ]
        .into_iter()
        .collect(),
        ..SwaggerOptions::default()
    };

    ApplicationFactory::create(AppModule::new(config.movie_endpoint))
        .swagger_with(document, swagger)?
        .pipeline(HttpPipeline::new().middleware(RequestIdMiddleware))
        .configure_router(|router| router.layer(cors))
        .listen(config.address)
        .await?;
    Ok(())
}
