mod env;
mod interface;
mod swagger;
mod validators;

use arcadia_framework::config::{BaseConfig, ConfigError};

pub use env::{get_cookie_secret, get_passport_config};
pub use interface::{GatewayConfig, PassportConfig};
pub use swagger::configure_swagger;
pub use validators::cors::get_cors_config;
pub use validators::validation_pipe::get_validation_pipe_config;

impl GatewayConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        let source = BaseConfig::from_layered_env(".")?;
        let http = env::HTTP_ENV.load(&source)?;

        Ok(Self {
            address: http.address,
            movie_endpoint: env::MOVIE_ENV.load(&source)?,
            origins: http.origins,
        })
    }
}
