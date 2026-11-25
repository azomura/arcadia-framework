mod core;
mod modules;
mod shared;

use arcadia_framework::{ApplicationFactory, http::HttpPipeline};
use tea_cinema::config::Config;

use core::AppModule;
use shared::request_id::RequestIdMiddleware;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_env()?;
    ApplicationFactory::create(AppModule::new(config.movie_grpc_endpoint))
        .pipeline(HttpPipeline::new().middleware(RequestIdMiddleware))
        .listen(config.http_addr)
        .await?;
    Ok(())
}
