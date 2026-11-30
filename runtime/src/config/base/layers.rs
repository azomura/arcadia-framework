use super::{BaseConfig, ConfigError, ConfigOptions, ProjectPaths};

impl BaseConfig {
    /// Read the process environment and optional dotenv layers at the given root.
    pub fn from_layered_env(root: impl Into<std::path::PathBuf>) -> Result<Self, ConfigError> {
        Self::from_layered_env_with(root, ConfigOptions::default())
    }

    pub fn from_layered_env_with(
        root: impl Into<std::path::PathBuf>, options: ConfigOptions,
    ) -> Result<Self, ConfigError> {
        Self::init_logger()?;
        options.warn();
        let paths = if options.skip_env_files {
            ProjectPaths::process_only(root)
        } else {
            let name = Self::layer_name()?;
            ProjectPaths::layered(root, name.as_deref())?
        };
        let mut config = Self::from_optional_files(std::env::vars_os(), paths)?;
        config.options = options;
        Ok(config)
    }

    fn layer_name() -> Result<Option<String>, ConfigError> {
        match std::env::var("NODE_ENV") {
            Ok(name) => Ok(Some(name)),
            Err(std::env::VarError::NotPresent) => Ok(None),
            Err(std::env::VarError::NotUnicode(_)) => {
                Err(ConfigError::new("NODE_ENV", "must contain valid Unicode"))
            }
        }
    }
}
