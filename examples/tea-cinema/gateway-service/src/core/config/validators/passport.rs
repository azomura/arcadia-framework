use arcadia_framework::config::{BaseConfig, ConfigError, validate_text};

use super::super::env;

pub struct PassportConfig {
    pub secret_key: String,
}

pub fn get_passport_config(config: &BaseConfig) -> Result<PassportConfig, ConfigError> {
    let secret_key = config.read(&env::PASSPORT_SECRET_KEY)?;
    validate_text(&env::PASSPORT_SECRET_KEY, &secret_key)?;
    Ok(PassportConfig { secret_key })
}

pub fn get_cookie_secret(config: &BaseConfig) -> Result<String, ConfigError> {
    let secret = config.read(&env::COOKIES_SECRET)?;
    validate_text(&env::COOKIES_SECRET, &secret)?;
    Ok(secret)
}
