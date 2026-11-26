use super::ApplicationFactory;
use crate::{
    config::ConfigError,
    core::logger::{LoggerBuilder, LoggerError},
};

impl ApplicationFactory {
    /// Load startup configuration after the shared logger is installed.
    ///
    /// A configuration error is logged and drained to disk before returning `Ok(None)`.
    /// The caller should exit with a failure status in that case.
    pub fn load_config<T>(
        load: impl FnOnce() -> Result<T, ConfigError>,
    ) -> Result<Option<T>, LoggerError> {
        Self::load_config_with_logger(LoggerBuilder::new(), load)
    }

    /// Set up a custom logger before reading or validating configuration.
    pub fn load_config_with_logger<T>(
        builder: LoggerBuilder, load: impl FnOnce() -> Result<T, ConfigError>,
    ) -> Result<Option<T>, LoggerError> {
        let logger = builder.install()?;
        match load() {
            Ok(config) => Ok(Some(config)),
            Err(error) => {
                crate::critical!(error = %error, "Failed to load application configuration");
                logger.flush_and_close();
                Ok(None)
            }
        }
    }
}
