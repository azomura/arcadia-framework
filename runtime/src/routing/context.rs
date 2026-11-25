use axum::{Extension, Router, middleware};

use crate::discovery::DiscoveryService;
use crate::{Container, Controller, GlobalModule, Injectable, Module, ModuleRef, Scope};

mod providers;

pub struct ModuleContext {
    container: Container,
    router: Router,
}

impl ModuleContext {
    pub fn new() -> Self {
        Self { container: Container::default(), router: Router::new() }
    }

    pub(crate) fn with_container(container: Container) -> Self {
        Self { container, router: Router::new() }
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
        let mut child = Self { container: self.container.child(), router: Router::new() };
        module.register(&mut child);
        self.container.import_exports(&child.container);
        self.merge(child.router);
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

    pub fn finish(self) -> Router {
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
