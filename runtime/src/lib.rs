pub mod application;
pub mod config;
pub mod core;
pub mod discovery;
pub mod http;
pub mod routing;
pub mod testing;
pub mod transports;

pub use application::{
    Application, ApplicationFactory, Container, Injectable, Injected, InjectedToken, Lazy,
    Lifecycle, MiddlewareOptions, ModuleRef, ProviderToken, RequestContainer, RequestExtension,
    Scope,
};
pub use discovery::{DiscoveryService, ProviderDescriptor};
pub use http::HttpException;
pub use routing::{
    Controller, DynamicModule, ForwardRef, GlobalModule, Module, ModuleContext, forward_ref,
};
pub use testing::{CompiledModule, TestingModule};
#[cfg(feature = "grpc")]
pub use {application::grpc::GrpcModule, tonic};
pub use {axum, serde, serde_json, tokio, tower, utoipa};
