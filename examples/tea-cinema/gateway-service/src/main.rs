pub mod core;
mod modules;
mod shared;

use arcadia_framework::{ApplicationFactory, Module, http::HttpPipeline};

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

    ApplicationFactory::create(AppModule::new(config.movie_endpoint))
        .swagger(document)
        .pipeline(HttpPipeline::new().middleware(RequestIdMiddleware))
        .configure_router(|router| router.layer(cors))
        .listen(config.address)
        .await?;
    Ok(())
}
