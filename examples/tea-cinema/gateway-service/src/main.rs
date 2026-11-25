pub mod core;
mod modules;
mod shared;

use arcadia_framework::{ApplicationFactory, http::HttpPipeline};

use core::{
    AppModule,
    config::{GatewayConfig, get_cors_config},
};
use shared::middleware::request_id::RequestIdMiddleware;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = GatewayConfig::from_env()?;
    let cors = get_cors_config(&config);
    ApplicationFactory::create(AppModule::new(config.movie_endpoint))
        .pipeline(HttpPipeline::new().middleware(RequestIdMiddleware))
        .configure_router(|router| router.layer(cors))
        .listen(config.address)
        .await?;
    Ok(())
}
