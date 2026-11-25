use arcadia_framework::config::ConfigField;

pub(super) const GRPC_HOST: ConfigField =
    ConfigField::new("GRPC_HOST", "gRPC bind IP").with_default("127.0.0.1");
pub(super) const GRPC_PORT: ConfigField =
    ConfigField::new("GRPC_PORT", "gRPC port").with_default("50051");
