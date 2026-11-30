use super::ModuleContext;
use crate::{Container, Injectable, Lifecycle, ProviderToken, Scope};

impl ModuleContext {
    pub fn provide<T: Injectable + Send + Sync + 'static>(&mut self) {
        self.provide_scoped::<T>(Scope::Singleton);
    }

    pub fn provide_scoped<T: Injectable + Send + Sync + 'static>(&mut self, scope: Scope) {
        self.container.register::<T>(scope);
    }

    pub fn export<T: Send + Sync + 'static>(&mut self) {
        self.container.export::<T>();
    }

    pub fn value<T: Send + Sync + 'static>(&mut self, token: ProviderToken<T>, value: T) {
        self.container.insert_token(token, value);
    }

    pub fn factory<T, F>(&mut self, token: ProviderToken<T>, scope: Scope, factory: F)
    where
        T: Send + Sync + 'static,
        F: Fn(&Container) -> T + Send + Sync + 'static,
    {
        self.container.register_factory(token, scope, factory);
    }

    pub fn async_factory<T, F, Fut>(&mut self, factory: F)
    where
        T: Send + Sync + 'static,
        F: Fn(Container) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = T> + Send + 'static,
    {
        self.container.register_async_factory(factory);
    }

    pub fn export_token<T: Send + Sync + 'static>(&mut self, token: ProviderToken<T>) {
        self.container.export_token(token);
    }

    pub fn lifecycle<T: Lifecycle + 'static>(&mut self) {
        self.container.register_lifecycle::<T>();
    }
}
