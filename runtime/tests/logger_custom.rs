use std::{
    fs, io,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

use arcadia_framework::{ApplicationFactory, config::ConfigError, core::logger::LoggerBuilder};
use tracing::{Event, Subscriber};
use tracing_subscriber::{Layer, layer::Context};

struct Capture(Arc<Mutex<Vec<u8>>>);

impl io::Write for Capture {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

struct CountRequests(Arc<AtomicUsize>);

impl<S: Subscriber> Layer<S> for CountRequests {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        if event.metadata().target() == "custom_startup" {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }
}

#[test]
fn bootstrap_installs_custom_sinks_before_loading_and_drains_a_critical_error() {
    let directory =
        std::env::temp_dir().join(format!("arcadia-custom-logs-{}", std::process::id()));
    let console = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&console);
    let observed = Arc::new(AtomicUsize::new(0));
    let builder = LoggerBuilder::new()
        .directory(&directory)
        .console_writer(move || Capture(Arc::clone(&capture)))
        .console_format(|record| format!("console {} {}", record.label, record.message))
        .file_format(|record| {
            format!(
                "file {} {} {} [{}] {:?} {}\x1b[0m",
                record.timestamp,
                record.label,
                record.target,
                record.spans.join("/"),
                record.fields,
                record.message
            )
        })
        .layer(CountRequests(Arc::clone(&observed)));

    let config = ApplicationFactory::load_config_with_logger(builder, || {
        let span = tracing::info_span!("loader");
        let _entered = span.enter();
        tracing::info!(target: "custom_startup", port = 8000, "reading configuration");
        tracing::trace!(target: "custom_startup", "hidden trace");
        Ok(8000)
    })
    .unwrap();
    assert_eq!(config, Some(8000));
    assert_eq!(observed.load(Ordering::Relaxed), 1);

    let failed = ApplicationFactory::load_config::<()>(|| {
        Err(ConfigError::new("APP_NAME", "required value is missing"))
    })
    .unwrap();
    assert!(failed.is_none());
    let output = String::from_utf8(console.lock().unwrap().clone()).unwrap();
    assert!(output.contains("console INFO reading configuration"));
    assert!(output.contains("console CRITICAL Failed to load application configuration"));

    let files = fs::read_dir(&directory).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(files.len(), 1);
    let path = files[0].path();
    let contents = fs::read_to_string(&path).unwrap();
    assert!(contents.contains("INFO custom_startup [loader] [(\"port\", \"8000\")]"));
    assert!(contents.contains("APP_NAME: required value is missing"));
    assert!(!contents.contains("hidden trace"));
    assert!(!contents.contains('\x1b'));
    fs::remove_file(path).unwrap();
    fs::remove_dir(directory).unwrap();
}
