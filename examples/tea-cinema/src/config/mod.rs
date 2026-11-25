mod env;
mod interface;
mod validators;

pub use interface::Config;

impl Config {
    pub fn from_env() -> Result<Self, arcadia_framework::config::ConfigError> {
        validators::parse(&env::load()?)
    }
}
