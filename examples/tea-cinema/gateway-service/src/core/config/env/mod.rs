use arcadia_framework::config::ConfigField;

pub(super) const HTTP_HOST: ConfigField =
    ConfigField::new("HTTP_HOST", "HTTP bind address").with_default("127.0.0.1");
pub(super) const HTTP_PORT: ConfigField =
    ConfigField::new("HTTP_PORT", "HTTP port").with_default("3000");
pub(super) const HTTP_CORS: ConfigField =
    ConfigField::new("HTTP_CORS", "Allowed HTTP origins").with_default("http://localhost:5173");
pub(super) const MOVIE_GRPC_URL: ConfigField =
    ConfigField::new("MOVIE_GRPC_URL", "Movie gRPC endpoint")
        .with_default("http://127.0.0.1:50051");
pub(super) const COOKIES_SECRET: ConfigField =
    ConfigField::new("COOKIES_SECRET", "Cookie signing secret").secret();
pub(super) const PASSPORT_SECRET_KEY: ConfigField =
    ConfigField::new("PASSPORT_SECRET_KEY", "Passport signing secret").secret();
