use std::{str::FromStr, time::Duration};

use time::Date;

use super::BaseConfig;
use crate::config::{
    ConfigError, ConfigField, ConfigReader, validate_non_empty_text, validate_text,
};

impl ConfigReader for BaseConfig {
    fn read(&self, field: &ConfigField) -> Result<String, ConfigError> {
        self.values.read(field)
    }

    fn contains(&self, key: &str) -> bool {
        self.contains(key)
    }
}

impl BaseConfig {
    pub fn read(&self, field: &ConfigField) -> Result<String, ConfigError> {
        ConfigReader::read(self, field)
    }

    pub fn read_with<T>(
        &self, field: &ConfigField,
        validate: impl FnOnce(&ConfigField, &str) -> Result<T, ConfigError>,
    ) -> Result<T, ConfigError> {
        validate(field, &self.read(field)?)
    }

    pub fn read_text(&self, field: &ConfigField) -> Result<String, ConfigError> {
        let value = self.read(field)?;
        if self.options.allow_scalar_text {
            validate_non_empty_text(field, &value)?;
        } else {
            validate_text(field, &value)?;
        }
        Ok(value)
    }

    /// Run an application rule after the value has been parsed into its Rust type.
    pub fn check_rule(
        &self, validate: impl FnOnce() -> Result<(), ConfigError>,
    ) -> Result<(), ConfigError> {
        if self.options.skip_config_rules { Ok(()) } else { validate() }
    }

    pub fn optional_read(&self, field: &ConfigField) -> Result<Option<String>, ConfigError> {
        ConfigReader::optional_read(self, field)
    }

    pub fn parse<T: FromStr>(&self, field: &ConfigField, expected: &str) -> Result<T, ConfigError> {
        ConfigReader::parse(self, field, expected)
    }

    pub fn parse_or<T: FromStr>(
        &self, field: &ConfigField, expected: &str, default: T,
    ) -> Result<T, ConfigError> {
        ConfigReader::parse_or(self, field, expected, default)
    }

    pub fn comma_separated<T: FromStr>(
        &self, field: &ConfigField, expected: &str,
    ) -> Result<Vec<T>, ConfigError> {
        ConfigReader::comma_separated(self, field, expected)
    }

    pub fn date(&self, field: &ConfigField) -> Result<Option<Date>, ConfigError> {
        ConfigReader::date(self, field)
    }

    pub fn duration(&self, field: &ConfigField, max_seconds: u32) -> Result<Duration, ConfigError> {
        ConfigReader::duration(self, field, max_seconds)
    }
}
