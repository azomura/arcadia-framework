mod env;
mod interface;
mod validators;

use arcadia_framework::config::{BaseConfig, ConfigError, ConfigSection};

pub use interface::GatewayConfig;
pub use validators::cors::get_cors_config;
pub use validators::passport::{PassportConfig, get_cookie_secret, get_passport_config};
pub use validators::validation_pipe::get_validation_pipe_config;

impl GatewayConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::load(&BaseConfig::from_layered_env(".")?)
    }
}
