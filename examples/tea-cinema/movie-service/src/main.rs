mod core;
mod modules;

use arcadia_framework::ApplicationFactory;

use core::{AppModule, bootstrap, config::MovieConfig};
use modules::movie::MovieController;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = MovieConfig::from_env()?;
    let app = ApplicationFactory::create(AppModule::default());
    let controller = app.container().resolve::<MovieController>().as_ref().clone();
    bootstrap::serve(config.address, controller).await?;
    Ok(())
}
