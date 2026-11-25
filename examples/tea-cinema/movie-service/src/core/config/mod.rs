mod env;
mod interface;
mod validators;

use arcadia_framework::config::{BaseConfig, ConfigError, ConfigSection};

pub use interface::MovieConfig;

impl MovieConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::load(&BaseConfig::from_layered_env(".")?)
    }
}
