use super::fields::EventFields;

use std::{fmt, sync::Arc};

use tracing::{Event, Level, Subscriber};
use tracing_subscriber::{
    fmt::{
        FmtContext, FormatEvent, FormatFields,
        format::Writer,
        time::{FormatTime, SystemTime},
    },
    registry::LookupSpan,
};

/// Formatted values and tracing metadata available to a custom log formatter.
pub struct LogRecord<'a> {
    pub timestamp: &'a str,
    pub level: Level,
    pub label: &'static str,
    pub target: &'a str,
    pub spans: &'a [&'static str],
    pub message: &'a str,
    pub fields: &'a [(&'static str, String)],
}

pub(super) struct ColorFormatter(pub Option<Formatter>);
pub(super) type Formatter = Arc<dyn Fn(&LogRecord<'_>) -> String + Send + Sync>;

impl<S, N> FormatEvent<S, N> for ColorFormatter
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self, context: &FmtContext<'_, S, N>, mut writer: Writer<'_>, event: &Event<'_>,
    ) -> fmt::Result {
        let mut fields = EventFields::default();
        event.record(&mut fields);

        let (label, color) = match (event.metadata().level(), fields.kind.as_str()) {
            (&Level::ERROR, "CRITICAL") => ("CRITICAL", "1;97;41"),
            (&Level::INFO, "SUCCESS") => ("SUCCESS", "32"),
            (&Level::ERROR, _) => ("ERROR", "31"),
            (&Level::WARN, _) => ("WARN", "33"),
            (&Level::INFO, _) => ("INFO", "36"),
            (&Level::DEBUG, _) => ("DEBUG", "35"),
            (&Level::TRACE, _) => ("TRACE", "90"),
        };

        if let Some(format) = &self.0 {
            let mut timestamp = String::new();
            SystemTime.format_time(&mut Writer::new(&mut timestamp))?;
            let spans = context
                .event_scope()
                .map_or_else(Vec::new, |scope| scope.from_root().map(|span| span.name()).collect());
            let line = format(&LogRecord {
                timestamp: &timestamp,
                level: *event.metadata().level(),
                label,
                target: event.metadata().target(),
                spans: &spans,
                message: &fields.message,
                fields: &fields.details,
            });
            return if writer.has_ansi_escapes() {
                writeln!(writer, "{line}")
            } else {
                writeln!(writer, "{}", line.replace('\x1b', "\\x1b"))
            };
        }

        if writer.has_ansi_escapes() {
            write!(writer, "\x1b[{color}m")?;
        }
        SystemTime.format_time(&mut writer)?;
        write!(writer, " {label} [{}]", event.metadata().target())?;
        if let Some(scope) = context.event_scope() {
            for span in scope.from_root() {
                write!(writer, " [{}]", span.name())?;
            }
        }
        write!(writer, " {}", fields.message)?;
        for (key, value) in fields.details {
            write!(writer, " {key}={value}")?;
        }
        if writer.has_ansi_escapes() {
            write!(writer, "\x1b[0m")?;
        }
        writeln!(writer)
    }
}
