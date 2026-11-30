#![cfg(feature = "grpc")]

#[path = "support/logs.rs"]
mod logs;

use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
};

use arcadia_framework::{
    ApplicationFactory, Container, GrpcModule, Module, ModuleContext,
    tokio::{self, net::TcpListener, sync::oneshot},
    tonic::{service::Routes, transport::Endpoint},
};

struct RpcModule(Arc<AtomicU8>);

impl Module for RpcModule {
    fn register(self, context: &mut ModuleContext) {
        let state = self.0;
        context.container().insert(Arc::clone(&state));
        let startup = Arc::clone(&state);
        context.on_start(|| async move {
            startup.store(1, Ordering::SeqCst);
            Ok(())
        });
        context.on_shutdown(|| async move { state.store(3, Ordering::SeqCst) });
    }
}

impl GrpcModule for RpcModule {
    fn grpc_routes(container: &Container) -> Routes {
        let state = container.resolve::<Arc<AtomicU8>>();
        assert_eq!(state.swap(2, Ordering::SeqCst), 1);
        Routes::default()
    }
}

#[tokio::test]
async fn serves_grpc_after_module_startup_and_runs_shutdown_hooks() {
    logs::init_log();
    let state = Arc::new(AtomicU8::new(0));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint =
        Endpoint::from_shared(format!("http://{}", listener.local_addr().unwrap())).unwrap();
    let (stop, shutdown) = oneshot::channel();
    let server = tokio::spawn(
        ApplicationFactory::configure(RpcModule(Arc::clone(&state)))
            .serve_grpc(listener, async { shutdown.await.unwrap() }),
    );

    let channel = endpoint.connect().await.unwrap();
    assert_eq!(state.load(Ordering::SeqCst), 2);
    drop(channel);

    stop.send(()).unwrap();
    server.await.unwrap().unwrap();
    assert_eq!(state.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn grpc_bind_failure_runs_shutdown_hooks() {
    logs::init_log();
    let state = Arc::new(AtomicU8::new(0));
    let occupied = TcpListener::bind("127.0.0.1:0").await.unwrap();

    let error = ApplicationFactory::configure(RpcModule(Arc::clone(&state)))
        .listen_grpc(occupied.local_addr().unwrap())
        .await
        .unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::AddrInUse);
    assert_eq!(state.load(Ordering::SeqCst), 3);
}
