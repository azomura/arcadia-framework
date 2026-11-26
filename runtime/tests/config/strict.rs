use arcadia_framework::config::{
    BaseConfig, ConfigError, ConfigField, ConfigOptions, ProjectPaths, parse_port, validate_bool,
    validate_ip,
};

#[test]
fn typed_reads_distinguish_missing_values_and_invalid_values() {
    let root = std::env::temp_dir().join(format!("arcadia-strict-{}", std::process::id()));
    let source = BaseConfig::from_optional_files(
        [
            ("TEXT".into(), "true".into()),
            ("FLAG".into(), "false".into()),
            ("IP".into(), "::1".into()),
            ("PORT".into(), "65535".into()),
        ],
        ProjectPaths::layered(root, None).unwrap(),
    )
    .unwrap();
    let field = |name| ConfigField::new(name, "");
    assert_eq!(source.read_text(&field("TEXT")).unwrap_err().key(), "TEXT");
    assert!(!source.read_with(&field("FLAG"), validate_bool).unwrap());
    assert_eq!(source.read_with(&field("IP"), validate_ip).unwrap().to_string(), "::1");
    assert_eq!(source.read_with(&field("PORT"), parse_port).unwrap(), 65535);
    let error = source.read_with(&field("ARCADIA_MISSING_TEST_VALUE"), validate_ip).unwrap_err();
    assert!(error.to_string().contains("required value is missing"));
    let rule = source.check_rule(|| Err(ConfigError::new("TEXT", "expected : or #")));
    assert_eq!(rule.unwrap_err().to_string(), "TEXT: expected : or #");
}

#[test]
fn built_in_parsers_reject_other_scalar_types_and_invalid_ranges() {
    let field = ConfigField::new("VALUE", "");
    for value in ["true", "42"] {
        assert!(validate_ip(&field, value).unwrap_err().to_string().contains("boolean or number"));
    }
    for value in ["invalid", "256.0.0.1"] {
        assert_eq!(
            validate_ip(&field, value).unwrap_err().to_string(),
            "VALUE: expected an IPv4 or IPv6 address"
        );
    }
    for value in ["true", "-1", "+1", "65536", "1.5", "99999999999999"] {
        assert!(parse_port(&field, value).is_err());
    }
    for value in ["", "1", "FALSE", "yes"] {
        assert!(validate_bool(&field, value).is_err());
    }
}

#[test]
fn configuration_flags_are_independent_and_off_by_default() {
    let strict = ConfigOptions::from_args(["."]);
    assert!(!strict.allow_scalar_text);
    assert!(!strict.skip_config_rules);
    assert!(!strict.skip_env_files);

    let relaxed = ConfigOptions::from_args(["--allow-scalar-text", "--skip-env-files"]);
    assert!(relaxed.allow_scalar_text);
    assert!(!relaxed.skip_config_rules);
    assert!(relaxed.skip_env_files);
}
