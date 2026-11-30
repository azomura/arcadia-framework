use super::{Logger, LoggerBuilder, subscriber::subscriber};

use std::{
    path::Path,
    sync::{Mutex, OnceLock},
};

use tracing_subscriber::{EnvFilter, util::SubscriberInitExt};

pub type LoggerError = Box<dyn std::error::Error + Send + Sync>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LogEnvironment {
    Test,
    Dev,
    Release,
}

impl LogEnvironment {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Test => "test",
            Self::Dev => "dev",
            Self::Release => "release",
        }
    }
}

pub struct LogOptions {
    pub ansi: bool,
    pub environment: LogEnvironment,
}

impl Default for LogOptions {
    fn default() -> Self {
        Self { ansi: std::env::var_os("NO_COLOR").is_none(), environment: environment() }
    }
}

pub fn init(directory: impl AsRef<Path>) -> Result<Logger, LoggerError> {
    init_with_options(directory, LogOptions::default())
}

pub fn init_with_options(
    directory: impl AsRef<Path>, options: LogOptions,
) -> Result<Logger, LoggerError> {
    let mut builder = LoggerBuilder::new().directory(directory.as_ref());
    builder.options = options;
    open(builder)
}

pub fn init_global(directory: impl AsRef<Path>) -> Result<&'static Logger, LoggerError> {
    LoggerBuilder::new().directory(directory.as_ref()).install()
}

pub(super) fn install_global(builder: LoggerBuilder) -> Result<&'static Logger, LoggerError> {
    static LOGGER: OnceLock<Logger> = OnceLock::new();
    static INIT_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

    let _lock = INIT_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();
    if let Some(logger) = LOGGER.get() {
        return Ok(logger);
    }

    let logger = open(builder)?;
    Ok(LOGGER.get_or_init(move || logger))
}

fn open(builder: LoggerBuilder) -> Result<Logger, LoggerError> {
    let environment = builder.options.environment;
    let logger = Logger::open(&builder.directory, environment.as_str())?;
    subscriber(logger.writer.clone(), filter(environment), builder).try_init()?;
    if let Some(path) = logger.path().parent() {
        tracing::debug!(root = %path.display(), "Logger paths resolved");
    }
    tracing::debug!(
        environment = environment.as_str(),
        file = %logger.path().display(),
        "File logging initialized"
    );
    Ok(logger)
}

fn filter(environment: LogEnvironment) -> EnvFilter {
    let level = match environment {
        LogEnvironment::Dev => "debug",
        LogEnvironment::Test | LogEnvironment::Release => "info",
    };
    EnvFilter::new(format!("{level},h2=info,hyper_util=info,tonic=info,tower=info"))
}

fn environment() -> LogEnvironment {
    if cfg!(test) || std::env::var_os("RUST_TEST_THREADS").is_some() {
        LogEnvironment::Test
    } else if cfg!(debug_assertions) {
        LogEnvironment::Dev
    } else {
        LogEnvironment::Release
    }
}

#[cfg(test)]
mod tests {
    use super::{LogEnvironment, filter};
    use tracing::Level;
    use tracing_subscriber::prelude::*;

    #[test]
    fn debug_logging_keeps_application_events_without_transport_frames() {
        let subscriber = tracing_subscriber::registry().with(filter(LogEnvironment::Dev));
        tracing::subscriber::with_default(subscriber, || {
            assert!(tracing::enabled!(target: "arcad::config", Level::DEBUG));
            assert!(!tracing::enabled!(target: "h2::codec", Level::DEBUG));
            assert!(!tracing::enabled!(target: "tonic::transport", Level::DEBUG));
            assert!(tracing::enabled!(target: "tonic::transport", Level::WARN));
        });
    }
}
