#[path = "../support/logs.rs"]
mod logs;

use std::sync::Arc;

use arcadia_framework::{
    ApplicationFactory, Controller, DynamicModule, Lazy, Lifecycle, Module, ModuleContext,
    ProviderToken, RequestExtension,
};
use arcadia_macros::{controller, injectable, module};
use axum::{body::Body, http::Request};
use tower::ServiceExt;
use utoipa::openapi::OpenApi;

const VALUE_TOKEN: ProviderToken<u32> = ProviderToken::new("value");
const FACTORY_TOKEN: ProviderToken<String> = ProviderToken::new("factory");
const REQUEST_TOKEN: ProviderToken<u64> = ProviderToken::new("request");
const TRANSIENT_TOKEN: ProviderToken<bool> = ProviderToken::new("transient");

#[derive(Clone)]
struct AppService;
struct OptionalService;
const OPTIONAL_TOKEN: ProviderToken<OptionalService> = ProviderToken::new("optional");

#[derive(Clone)]
struct CycleA {
    b: Lazy<CycleB>,
}

#[injectable]
impl CycleA {
    fn new(b: Lazy<CycleB>) -> Self {
        Self { b }
    }
}

#[derive(Clone)]
struct CycleB {
    a: Arc<CycleA>,
}

#[injectable]
impl CycleB {
    fn new(a: Arc<CycleA>) -> Self {
        Self { a }
    }
}

#[injectable]
impl AppService {
    fn new() -> Self {
        Self
    }
}

#[derive(Clone)]
struct AppController {
    service: Arc<AppService>,
    optional: Option<Arc<OptionalService>>,
    optional_token: Option<Arc<OptionalService>>,
}

#[controller(path = "/app", tag = "App", description = "Application API")]
#[injectable]
impl AppController {
    fn new(
        service: Arc<AppService>, optional: Option<Arc<OptionalService>>,
        #[inject(OPTIONAL_TOKEN)] optional_token: Option<Arc<OptionalService>>,
    ) -> Self {
        Self { service, optional, optional_token }
    }

    #[utoipa::path(get, path = "/")]
    #[get("/")]
    async fn index(&self, RequestExtension(value): RequestExtension<&'static str>) -> &'static str {
        let _ = &self.service;
        let _ = &self.optional;
        let _ = &self.optional_token;
        value
    }
}

#[derive(Default)]
#[module(controllers(AppController), providers(AppService, CycleA, CycleB))]
struct AppModule {}

#[derive(Default)]
#[module(
    values(VALUE_TOKEN => 7),
    factories(FACTORY_TOKEN => |_: &arcadia_framework::Container| String::from("factory")),
    request_factories(REQUEST_TOKEN => |_: &arcadia_framework::Container| 8_u64),
    transient_factories(TRANSIENT_TOKEN => |_: &arcadia_framework::Container| true),
    token_exports(VALUE_TOKEN)
)]
struct ProviderModule {}

#[derive(Default)]
struct LifecycleProvider;

#[injectable]
impl LifecycleProvider {
    fn new() -> Self {
        Self
    }
}

impl Lifecycle for LifecycleProvider {}

#[derive(Default)]
struct ImportedModule;

impl Module for ImportedModule {
    fn register(self, _: &mut ModuleContext) {}

    fn openapi() -> OpenApi {
        OpenApi::default()
    }
}

#[derive(Default)]
#[module(
    imports(ImportedModule),
    providers(AppService, LifecycleProvider),
    exports(AppService),
    request(AppService),
    transient(AppService),
    lifecycle(LifecycleProvider),
    globals(ImportedModule),
    dynamic(DynamicModule::new(|_: &mut ModuleContext| {})),
    controllers(AppController)
)]
struct AllOptionsModule {}

#[tokio::test]
async fn macros_build_module_controller_and_inject_provider() {
    logs::init_log();
    let response = ApplicationFactory::create(AppModule {})
        .into_router()
        .layer(axum::Extension("ok"))
        .oneshot(Request::builder().uri("/app/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), 200);
}

#[test]
fn lazy_forward_ref_breaks_cyclic_provider_resolution() {
    logs::init_log();
    let application = ApplicationFactory::create(AppModule {});
    let first = application.container().resolve::<CycleA>();
    let second = first.b.get();

    assert!(Arc::ptr_eq(&first, &second.a));
}

#[test]
fn module_macro_registers_values_factories_and_exports() {
    logs::init_log();
    let application = ApplicationFactory::create(ProviderModule {});
    assert_eq!(*application.container().resolve_token(VALUE_TOKEN), 7);
    assert_eq!(application.container().resolve_token(FACTORY_TOKEN).as_str(), "factory");
    assert_eq!(*application.container().resolve_token(REQUEST_TOKEN), 8);
    assert!(*application.container().resolve_token(TRANSIENT_TOKEN));
}

#[test]
fn module_macro_expands_all_registration_groups_and_openapi_metadata() {
    logs::init_log();
    let application = ApplicationFactory::create(AllOptionsModule::default());
    assert!(application.container().contains::<AppService>());
    assert!(!AppController::openapi().paths.paths.is_empty());
}

struct ConfiguredModule(u32);

impl Module for ConfiguredModule {
    fn register(self, context: &mut ModuleContext) {
        context.container().insert(self.0);
        context.export::<u32>();
    }

    fn openapi() -> OpenApi {
        OpenApi::default()
    }
}

struct ConfigConsumer(Arc<u32>);

#[derive(Default)]
struct ConsumerModule;

impl Module for ConsumerModule {
    fn register(self, context: &mut ModuleContext) {
        let value = context.container().resolve::<u32>();
        context.container().insert(ConfigConsumer(value));
        context.export::<ConfigConsumer>();
    }

    fn openapi() -> OpenApi {
        OpenApi::default()
    }
}

#[module]
struct ConfiguredAppModule {
    #[import]
    consumer: ConsumerModule,
    #[import(global)]
    configured: ConfiguredModule,
}

#[test]
fn configured_global_import_exports_the_same_instance_to_feature_modules() {
    let (container, _) =
        ConfiguredAppModule { consumer: ConsumerModule, configured: ConfiguredModule(42) }
            .into_parts();
    let value = container.resolve::<u32>();
    assert_eq!(*value, 42);
    assert!(Arc::ptr_eq(&value, &container.resolve::<ConfigConsumer>().0));
}

#[derive(Default)]
struct GlobalDefaults;

impl Module for GlobalDefaults {
    fn register(self, context: &mut ModuleContext) {
        ConfiguredModule(42).register(context);
    }

    fn openapi() -> OpenApi {
        OpenApi::default()
    }
}

#[module(imports(ConsumerModule), globals(GlobalDefaults))]
struct DeclarativeAppModule {}

#[test]
fn declarative_global_modules_register_before_feature_imports() {
    let (container, _) = DeclarativeAppModule {}.into_parts();
    let value = container.resolve::<u32>();
    assert_eq!(*value, 42);
    assert!(Arc::ptr_eq(&value, &container.resolve::<ConfigConsumer>().0));
}
