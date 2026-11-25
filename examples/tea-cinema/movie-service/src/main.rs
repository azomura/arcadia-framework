mod core;
mod modules;

use arcadia_framework::ApplicationFactory;
use tea_cinema::config::Config;

use core::{AppModule, bootstrap};
use modules::movie::MovieController;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_env()?;
    let app = ApplicationFactory::create(AppModule::default());
    let controller = app.container().resolve::<MovieController>().as_ref().clone();
    bootstrap::serve(config.movie_grpc_addr, controller).await?;
    Ok(())
}
