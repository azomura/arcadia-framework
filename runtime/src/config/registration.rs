use super::{BaseConfig, ConfigError};

/// A named factory that validates values and builds an application's typed configuration.
pub struct ConfigRegistration<T> {
    name: &'static str,
    factory: fn(&BaseConfig) -> Result<T, ConfigError>,
}

pub const fn register_as<T>(
    name: &'static str, factory: fn(&BaseConfig) -> Result<T, ConfigError>,
) -> ConfigRegistration<T> {
    ConfigRegistration { name, factory }
}

impl<T> ConfigRegistration<T> {
    pub const fn name(&self) -> &'static str {
        self.name
    }

    pub fn load(&self, config: &BaseConfig) -> Result<T, ConfigError> {
        (self.factory)(config)
    }
}
