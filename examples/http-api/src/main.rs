mod app_module;
mod config;
mod modules;

#[cfg(test)]
mod tests;

use arcadia_framework::{ApplicationFactory, Module};

use app_module::AppModule;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address = config::listen_address()?;
    ApplicationFactory::create(AppModule {})
        .request_metadata(config::request_metadata())
        .response_formatting(config::response_formatting())
        .swagger_with(AppModule::openapi(), config::swagger())?
        .listen(address)
        .await?;
    Ok(())
}
