use std::{ffi::OsString, sync::Arc};

use super::{ConfigError, ConfigValues};

mod project_paths;
mod reader;

pub use project_paths::{Environment, ProjectPaths};

#[derive(Clone)]
pub struct BaseConfig {
    paths: Arc<ProjectPaths>,
    pub(super) values: Arc<ConfigValues>,
}

impl BaseConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        crate::core::logger::init_global("logs")
            .map_err(|error| ConfigError::new("LOGGER", format!("critical: {error}")))?;
        Self::from_values(std::env::vars_os(), ProjectPaths::discover())
    }

    /// Read the process environment and optional dotenv layers at the given root.
    pub fn from_layered_env(root: impl Into<std::path::PathBuf>) -> Result<Self, ConfigError> {
        let name = match std::env::var("NODE_ENV") {
            Ok(name) => Some(name),
            Err(std::env::VarError::NotPresent) => None,
            Err(std::env::VarError::NotUnicode(_)) => {
                return Err(ConfigError::new("NODE_ENV", "must contain valid Unicode"));
            }
        };
        let paths = ProjectPaths::layered(root, name.as_deref())?;
        Self::from_optional_files(std::env::vars_os(), paths)
    }

    pub fn from_optional_files(
        values: impl IntoIterator<Item = (OsString, OsString)>, paths: ProjectPaths,
    ) -> Result<Self, ConfigError> {
        for path in paths.env_files() {
            tracing::debug!(
                path = %std::path::absolute(path).unwrap_or_else(|_| path.clone()).display(),
                "Environment file found"
            );
        }
        let values = ConfigValues::new(values).with_files(paths.env_files())?;
        Ok(Self { paths: Arc::new(paths), values: Arc::new(values) })
    }

    pub fn from_values(
        values: impl IntoIterator<Item = (OsString, OsString)>, paths: ProjectPaths,
    ) -> Result<Self, ConfigError> {
        if paths.env_files().is_empty() {
            tracing::error!(
                log_kind = "CRITICAL",
                environment = %paths.environment(),
                root = %paths.root().display(),
                "No environment configuration file found; expected .env.{0} or .env",
                paths.environment()
            );
            return Err(ConfigError::new(
                "ENV_FILE",
                "critical: expected environment-specific .env file or .env",
            ));
        }
        Self::from_optional_files(values, paths)
    }

    pub fn from_values_at(
        values: impl IntoIterator<Item = (OsString, OsString)>, root: impl Into<std::path::PathBuf>,
    ) -> Result<Self, ConfigError> {
        Self::from_values(values, ProjectPaths::discover_at(root))
    }

    pub fn paths(&self) -> &ProjectPaths {
        &self.paths
    }

    pub fn optional(&self, key: &str) -> Result<Option<String>, ConfigError> {
        self.values.optional(key)
    }

    pub fn contains(&self, key: &str) -> bool {
        self.values.contains(key)
    }
}
