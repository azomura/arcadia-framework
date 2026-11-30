use std::ffi::OsStr;

/// Explicit startup options. Missing values and typed parsing stay checked.
#[derive(Clone, Copy, Debug, Default)]
pub struct ConfigOptions {
    pub allow_scalar_text: bool,
    pub skip_config_rules: bool,
    pub skip_env_files: bool,
}

impl ConfigOptions {
    /// Collect supported flags while leaving unrelated arguments to the application.
    pub fn from_args(args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Self {
        let mut options = Self::default();
        for arg in args {
            match arg.as_ref().to_str() {
                Some("--allow-scalar-text") => options.allow_scalar_text = true,
                Some("--skip-config-rules") => options.skip_config_rules = true,
                Some("--skip-env-files") => options.skip_env_files = true,
                _ => {}
            }
        }
        options
    }

    pub(super) fn warn(self) {
        if self.allow_scalar_text {
            tracing::warn!("Scalar-looking configuration text is allowed");
        }
        if self.skip_config_rules {
            tracing::warn!("Custom configuration rules are disabled");
        }
        if self.skip_env_files {
            tracing::warn!("Environment files are disabled; using process variables");
        }
    }
}
