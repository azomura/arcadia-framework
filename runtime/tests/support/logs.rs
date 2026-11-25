pub fn init_log() {
    let directory =
        std::env::temp_dir().join(format!("arcadia-integration-{}", std::process::id()));
    arcadia_framework::core::logger::init_global(directory).unwrap();
}
