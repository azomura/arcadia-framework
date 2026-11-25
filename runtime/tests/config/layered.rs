use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

use arcadia_framework::config::{BaseConfig, ConfigField, ProjectPaths, register_as};

#[test]
fn layered_dotenv_merges_local_environment_and_defaults() {
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let root = std::env::temp_dir().join(format!("arcadia-layers-{stamp}"));
    fs::create_dir(&root).unwrap();
    fs::write(root.join(".env"), "HOST=localhost\nPORT=3000\nMODE=base\n").unwrap();
    fs::write(root.join(".env.development"), "PORT=3100\nMODE=dev\n").unwrap();
    fs::write(root.join(".env.development.local"), "PORT=3200\nMODE=local\n").unwrap();

    let paths = ProjectPaths::layered(&root, Some("development")).unwrap();
    let config =
        BaseConfig::from_optional_files([("MODE".into(), "process".into())], paths).unwrap();
    assert_eq!(config.read(&ConfigField::new("HOST", "")).unwrap(), "localhost");
    let http = register_as("http", |source| {
        source.parse::<u16>(&ConfigField::new("PORT", ""), "expected a port")
    });
    assert_eq!(http.name(), "http");
    assert_eq!(http.load(&config).unwrap(), 3200);
    assert_eq!(config.read(&ConfigField::new("MODE", "")).unwrap(), "process");
    assert!(ProjectPaths::layered(&root, Some("../other")).is_err());

    let paths = ProjectPaths::layered(root.join("absent"), Some("development")).unwrap();
    let config = BaseConfig::from_optional_files([], paths).unwrap();
    assert_eq!(config.read(&ConfigField::new("PORT", "").with_default("42")).unwrap(), "42");
    for file in [".env", ".env.development", ".env.development.local"] {
        fs::remove_file(root.join(file)).unwrap();
    }
    fs::remove_dir(root).unwrap();
}
