use std::{future::Future, io, pin::Pin};

use axum::{Extension, Router, middleware};

use crate::discovery::DiscoveryService;
use crate::{Container, Controller, GlobalModule, Injectable, Module, ModuleRef, Scope};

mod providers;

type LifecycleTask<T> = Box<dyn FnOnce() -> Pin<Box<dyn Future<Output = T> + Send>> + Send + Sync>;
pub(crate) type ShutdownTask = LifecycleTask<()>;

pub struct ModuleContext {
    container: Container,
    router: Router,
    startups: Vec<LifecycleTask<io::Result<()>>>,
    shutdowns: Vec<ShutdownTask>,
}

impl ModuleContext {
    pub fn new() -> Self {
        Self::with_container(Container::default())
    }

    pub(crate) fn with_container(container: Container) -> Self {
        Self { container, router: Router::new(), startups: Vec::new(), shutdowns: Vec::new() }
    }

    pub fn container(&self) -> &Container {
        &self.container
    }

    pub fn module_ref(&self) -> ModuleRef {
        ModuleRef::new(self.container.clone())
    }

    pub fn discovery(&self) -> DiscoveryService {
        DiscoveryService::new(self.container.clone())
    }

    pub fn controller<T: Controller + Injectable>(&mut self) {
        self.container.register::<T>(Scope::Request);
        self.router = std::mem::take(&mut self.router)
            .merge(T::create(&self.container).routes_with_container(self.container.clone()));
    }

    pub fn controller_instance<T: Controller>(&mut self, controller: T) {
        self.router = std::mem::take(&mut self.router).merge(controller.routes());
    }

    pub fn merge(&mut self, router: Router) {
        self.router = std::mem::take(&mut self.router).merge(router);
    }

    pub fn import(&mut self, module: impl crate::Module) {
        let mut child = Self::with_container(self.container.child());
        module.register(&mut child);
        self.container.import_exports(&child.container);
        self.merge(child.router);
        self.startups.extend(child.startups);
        self.shutdowns.extend(child.shutdowns);
    }

    pub fn forward_ref<F, M>(&mut self, factory: F)
    where
        F: FnOnce() -> M + Send + 'static,
        M: Module,
    {
        self.import(crate::ForwardRef::new(factory));
    }

    pub fn import_global(&mut self, module: GlobalModule<impl Module>) {
        module.register(self);
    }

    /// Register work awaited by `ApplicationFactory::try_create_async` before it returns.
    pub fn on_start<F, Fut>(&mut self, task: F)
    where
        F: FnOnce() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = io::Result<()>> + Send + 'static,
    {
        self.startups.push(Box::new(|| Box::pin(task())));
    }

    /// Register cleanup awaited after the server drains in-flight requests.
    pub fn on_shutdown<F, Fut>(&mut self, task: F)
    where
        F: FnOnce() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        self.shutdowns.push(Box::new(|| Box::pin(task())));
    }

    pub(crate) async fn start(&mut self) -> io::Result<()> {
        for task in std::mem::take(&mut self.startups) {
            task().await?;
        }
        Ok(())
    }

    pub(crate) fn take_shutdown_tasks(&mut self) -> Vec<ShutdownTask> {
        std::mem::take(&mut self.shutdowns)
    }

    pub fn finish(self) -> Router {
        assert!(
            self.startups.is_empty() && self.shutdowns.is_empty(),
            "modules with async lifecycle tasks require ApplicationFactory::try_create_async"
        );
        self.router
            .layer(middleware::from_fn(crate::application::request::context))
            .layer(Extension(self.container))
    }

    pub(crate) fn finish_parts(self) -> (Container, Router) {
        let container = self.container.clone();
        (container, self.finish())
    }
}

impl Default for ModuleContext {
    fn default() -> Self {
        Self::new()
    }
}
