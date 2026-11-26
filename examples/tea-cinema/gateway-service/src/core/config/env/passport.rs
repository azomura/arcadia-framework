use arcadia_framework::config::{
    BaseConfig, ConfigError, ConfigField, ConfigRegistration, register_as, validate_non_empty_text,
};

use super::super::interface::PassportConfig;

const PASSPORT_SECRET_KEY: ConfigField =
    ConfigField::new("PASSPORT_SECRET_KEY", "Passport signing secret").secret();
const COOKIES_SECRET: ConfigField =
    ConfigField::new("COOKIES_SECRET", "Cookie signing secret").secret();

const PASSPORT_ENV: ConfigRegistration<PassportConfig> = register_as("passport", |source| {
    Ok(PassportConfig { secret_key: secret(source, &PASSPORT_SECRET_KEY)? })
});
const COOKIES_ENV: ConfigRegistration<String> =
    register_as("cookies", |source| secret(source, &COOKIES_SECRET));

pub fn get_passport_config(source: &BaseConfig) -> Result<PassportConfig, ConfigError> {
    PASSPORT_ENV.load(source)
}

pub fn get_cookie_secret(source: &BaseConfig) -> Result<String, ConfigError> {
    COOKIES_ENV.load(source)
}

fn secret(source: &BaseConfig, field: &ConfigField) -> Result<String, ConfigError> {
    let value = source.read(field)?;
    validate_non_empty_text(field, &value)?;
    Ok(value)
}
