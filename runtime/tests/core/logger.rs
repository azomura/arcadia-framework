use std::{fs, path::PathBuf};

use arcadia_framework::core::logger::{LogEnvironment, LogOptions, init_with_options};

fn test_directory() -> PathBuf {
    std::env::temp_dir().join(format!(
        "arcadia-logger-{}-{}",
        std::process::id(),
        std::thread::current().name().unwrap_or("test")
    ))
}

#[test]
fn logger_creates_unique_environment_file_without_ansi() {
    let directory = test_directory();
    let _ = fs::remove_dir_all(&directory);
    let logger =
        init_with_options(&directory, LogOptions { ansi: false, environment: LogEnvironment::Dev })
            .unwrap();
    let path = logger.path().to_owned();
    assert!(path.file_name().unwrap().to_string_lossy().contains("_dev_"));
    assert!(path.exists());

    tracing::info!(log_kind = "SUCCESS", answer = 42, "logger is ready");
    drop(logger);
    let contents = fs::read_to_string(&path).unwrap();
    let lines: Vec<_> = contents.lines().collect();
    assert!(lines[0].contains("DEBUG"));
    assert!(lines[0].contains("Logger paths resolved"));
    assert!(lines[0].contains(&directory.display().to_string()));
    assert!(lines[1].contains("DEBUG"));
    assert!(lines[1].contains("File logging initialized"));
    assert!(lines[1].contains(&path.display().to_string()));
    assert!(contents.contains("SUCCESS"));
    assert!(contents.contains("logger is ready"));
    assert!(!contents.contains("\u{1b}["));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn logger_environment_and_default_options_are_consistent() {
    assert_eq!(LogEnvironment::Test.as_str(), "test");
    assert_eq!(LogEnvironment::Dev.as_str(), "dev");
    assert_eq!(LogEnvironment::Release.as_str(), "release");
    let options = LogOptions::default();
    assert!(matches!(options.environment, LogEnvironment::Test | LogEnvironment::Dev));
}
