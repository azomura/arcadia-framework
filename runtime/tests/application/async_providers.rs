#[path = "../support/logs.rs"]
mod logs;

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use arcadia_framework::{
    ApplicationFactory, Container, DynamicModule, Module, ModuleContext, ProviderToken, Scope,
};

struct AsyncService(String);
struct Service(Arc<String>);
const LABEL: ProviderToken<String> = ProviderToken::new("label");

struct FeatureModule;

impl Module for FeatureModule {
    fn register(self, context: &mut ModuleContext) {
        context.container().insert(String::from("ready"));
        context.async_factory::<AsyncService, _, _>(|container| async move {
            AsyncService((*container.resolve::<String>()).clone())
        });
        context.container().register_type_factory(Scope::Request, |container| {
            Service(container.resolve::<String>())
        });
        context.export::<Service>();
        context
            .factory(LABEL, Scope::Transient, |container| (*container.resolve::<String>()).clone());
        context.export_token(LABEL);
        context.export::<AsyncService>();
    }

    fn openapi() -> utoipa::openapi::OpenApi {
        utoipa::openapi::OpenApi::default()
    }
}

struct RootModule;

impl Module for RootModule {
    fn register(self, context: &mut ModuleContext) {
        context.import(FeatureModule);
    }

    fn openapi() -> utoipa::openapi::OpenApi {
        utoipa::openapi::OpenApi::default()
    }
}

#[tokio::test]
async fn imported_module_resolves_async_provider() {
    logs::init_log();
    let application = ApplicationFactory::create_async(RootModule).await;
    let service = application.container().resolve_async::<AsyncService>().await;

    assert_eq!(service.0, "ready");
}

#[test]
fn imported_factories_use_the_declaring_module_and_keep_the_request_scope() {
    let (container, _) = RootModule.into_parts();
    let request = container.request_scope();
    let service = request.resolve::<Service>();

    assert!(!container.contains::<String>());
    assert_eq!(service.0.as_str(), "ready");
    assert_eq!(request.resolve_token(LABEL).as_str(), "ready");
    assert!(Arc::ptr_eq(&service, &request.resolve::<Service>()));
    assert!(!Arc::ptr_eq(&service, &container.request_scope().resolve::<Service>()));
}

#[tokio::test]
async fn concurrent_async_resolutions_share_one_initialization() {
    let container = Container::new();
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    container.register_async_factory(move |_| {
        let count = count.clone();
        async move {
            count.fetch_add(1, Ordering::Relaxed);
            tokio::task::yield_now().await;
            AsyncService(String::from("ready"))
        }
    });

    let (first, second) = tokio::join!(
        container.resolve_async::<AsyncService>(),
        container.resolve_async::<AsyncService>(),
    );
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    assert!(Arc::ptr_eq(&first, &second));
}

#[tokio::test]
async fn configured_startup_awaits_work_registered_in_imports() {
    logs::init_log();
    let module = DynamicModule::new(|context| {
        context.import(DynamicModule::new(|child| {
            let status = child.container().resolve::<AtomicUsize>();
            child.on_start(move || async move {
                tokio::task::yield_now().await;
                status.store(1, Ordering::Relaxed);
                Ok(())
            });
        }));
    });
    let app = ApplicationFactory::try_create_async(module, |container| {
        container.insert(AtomicUsize::new(0));
        container.export::<AtomicUsize>();
    })
    .await
    .unwrap();
    assert_eq!(app.container().resolve::<AtomicUsize>().load(Ordering::Relaxed), 1);
}

#[tokio::test]
async fn failing_startup_aborts_creation_and_runs_cleanup() {
    logs::init_log();
    let stopped = Arc::new(AtomicUsize::new(0));
    let cleanup = stopped.clone();
    let module = DynamicModule::new(move |context| {
        context.on_start(|| async { Err(std::io::Error::other("startup failed")) });
        context.on_start(|| async { panic!("startup continued after an error") });
        context.on_shutdown(move || async move {
            cleanup.store(1, Ordering::Relaxed);
        });
    });
    let failure = ApplicationFactory::configure(module).build().await.err().unwrap();
    assert_eq!(failure.to_string(), "startup failed");
    assert_eq!(stopped.load(Ordering::Relaxed), 1);
}

#[tokio::test]
async fn listen_failure_runs_async_shutdown_tasks_in_reverse_order() {
    logs::init_log();
    let occupied = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let order = Arc::new(std::sync::Mutex::new(Vec::new()));
    let cleanup = order.clone();
    let module = DynamicModule::new(move |context| {
        let startup = cleanup.clone();
        context.on_start(move || async move {
            startup.lock().unwrap().push(0);
            Ok(())
        });
        for number in [1, 2] {
            let cleanup = cleanup.clone();
            context.on_shutdown(move || async move {
                cleanup.lock().unwrap().push(number);
            });
        }
    });
    let builder = ApplicationFactory::configure(module);
    assert!(order.lock().unwrap().is_empty());
    assert!(builder.listen(occupied.local_addr().unwrap()).await.is_err());
    assert_eq!(*order.lock().unwrap(), [0, 2, 1]);
}
