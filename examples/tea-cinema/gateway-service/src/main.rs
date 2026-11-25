pub mod core;
mod modules;
mod shared;

use arcadia_framework::{ApplicationFactory, Module, http::HttpPipeline};

use core::{
    AppModule,
    config::{GatewayConfig, configure_swagger, get_cors_config},
};
use shared::middleware::request_id::RequestIdMiddleware;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = GatewayConfig::from_env()?;
    let cors = get_cors_config(&config);
    let (document, swagger) = configure_swagger(AppModule::openapi());

    ApplicationFactory::create(AppModule::new(config.movie_endpoint))
        .swagger_with(document, swagger)?
        .pipeline(HttpPipeline::new().middleware(RequestIdMiddleware))
        .configure_router(|router| router.layer(cors))
        .listen(config.address)
        .await?;
    Ok(())
}
