use std::{io, path::PathBuf, sync::Arc};

use tracing::Subscriber;
use tracing_appender::non_blocking::NonBlocking;
use tracing_subscriber::{
    EnvFilter, Layer, Registry, fmt::writer::BoxMakeWriter, layer::SubscriberExt,
};

use super::{
    LogOptions, LogRecord, Logger, LoggerError,
    formatter::{ColorFormatter, Formatter},
    init,
};

/// Customize the logger before Arcadia enables its process-wide subscriber.
pub struct LoggerBuilder {
    pub(super) directory: PathBuf,
    pub(super) options: LogOptions,
    pub(super) console: BoxMakeWriter,
    pub(super) console_format: Option<Formatter>,
    pub(super) file_format: Option<Formatter>,
    pub(super) layers: Vec<Box<dyn Layer<Registry> + Send + Sync>>,
}

impl Default for LoggerBuilder {
    fn default() -> Self {
        Self {
            directory: "logs".into(),
            options: LogOptions::default(),
            console: BoxMakeWriter::new(io::stderr),
            console_format: None,
            file_format: None,
            layers: Vec::new(),
        }
    }
}

impl LoggerBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn directory(mut self, path: impl Into<PathBuf>) -> Self {
        self.directory = path.into();
        self
    }

    /// Redirect console output, for example to stdout or a test capture.
    pub fn console_writer<W>(mut self, writer: W) -> Self
    where
        W: for<'a> tracing_subscriber::fmt::MakeWriter<'a> + Send + Sync + 'static,
    {
        self.console = BoxMakeWriter::new(writer);
        self
    }

    pub fn console_format(
        mut self, format: impl Fn(&LogRecord<'_>) -> String + Send + Sync + 'static,
    ) -> Self {
        self.console_format = Some(Arc::new(format));
        self
    }

    pub fn file_format(
        mut self, format: impl Fn(&LogRecord<'_>) -> String + Send + Sync + 'static,
    ) -> Self {
        self.file_format = Some(Arc::new(format));
        self
    }

    /// Add a tracing layer. Use a per-layer filter to limit its events independently.
    pub fn layer(mut self, layer: impl Layer<Registry> + Send + Sync + 'static) -> Self {
        self.layers.push(Box::new(layer));
        self
    }

    /// Return the shared logger if it is already installed.
    pub fn install(self) -> Result<&'static Logger, LoggerError> {
        init::install_global(self)
    }
}

pub(super) fn subscriber(
    writer: NonBlocking, filter: EnvFilter, builder: LoggerBuilder,
) -> impl Subscriber + Send + Sync {
    let ansi = builder.options.ansi && std::env::var_os("NO_COLOR").is_none();
    let console = tracing_subscriber::fmt::layer()
        .with_ansi(ansi)
        .event_format(ColorFormatter(builder.console_format))
        .with_writer(builder.console);
    let file = tracing_subscriber::fmt::layer()
        .with_ansi(false)
        .event_format(ColorFormatter(builder.file_format))
        .with_writer(writer);

    let additional = (!builder.layers.is_empty()).then_some(builder.layers);
    tracing_subscriber::registry().with(additional).with(console).with(file).with(filter)
}
