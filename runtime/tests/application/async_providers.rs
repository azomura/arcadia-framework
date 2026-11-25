#[path = "../support/logs.rs"]
mod logs;

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use arcadia_framework::{
    ApplicationFactory, Container, Module, ModuleContext, ProviderToken, Scope,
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
