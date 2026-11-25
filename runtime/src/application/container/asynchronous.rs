use std::{
    any::{TypeId, type_name},
    future::Future,
    pin::Pin,
    sync::Arc,
};

use tokio::sync::OnceCell;

use super::{Binding, Container, Provider};

type AsyncFactory =
    Box<dyn Fn(Container) -> Pin<Box<dyn Future<Output = Provider> + Send>> + Send + Sync>;

pub(super) struct AsyncEntry {
    name: &'static str,
    factory: AsyncFactory,
    value: OnceCell<Provider>,
}

impl Container {
    pub fn contains_async<T: Send + Sync + 'static>(&self) -> bool {
        self.registry.async_factories.read().unwrap().contains_key(&TypeId::of::<T>())
    }

    pub fn register_async_factory<T, F, Fut>(&self, factory: F)
    where
        T: Send + Sync + 'static,
        F: Fn(Container) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = T> + Send + 'static,
    {
        let entry = AsyncEntry {
            name: type_name::<T>(),
            factory: Box::new(move |container| {
                let future = factory(container);
                Box::pin(async move { Arc::new(future.await) as Provider })
            }),
            value: OnceCell::new(),
        };
        self.registry
            .async_factories
            .write()
            .unwrap()
            .insert(TypeId::of::<T>(), Binding::local(entry));
    }

    pub async fn resolve_async<T: Send + Sync + 'static>(&self) -> Arc<T> {
        if let Some(value) = self.try_resolve::<T>() {
            return value;
        }
        let id = TypeId::of::<T>();
        let binding = self
            .registry
            .async_factories
            .read()
            .unwrap()
            .get(&id)
            .cloned()
            .unwrap_or_else(|| panic!("async provider {} is not registered", type_name::<T>()));
        resolve(self, &binding).await.downcast::<T>().expect("async provider type changed")
    }

    pub(super) fn initialized_async(&self, id: TypeId) -> Option<Provider> {
        self.registry.async_factories.read().unwrap().get(&id)?.value.value.get().cloned()
    }

    pub(crate) async fn initialize_async(&self) {
        let factories = self.registry.async_factories.read().unwrap().clone();
        for (id, binding) in factories {
            if !self.registry.entries.read().unwrap().contains_key(&id) {
                resolve(self, &binding).await;
            }
        }
    }
}

tokio::task_local! {
    static RESOLVING: Vec<usize>;
}

async fn resolve(container: &Container, binding: &Binding<AsyncEntry>) -> Provider {
    let entry = &binding.value;
    let key = Arc::as_ptr(entry) as usize;
    let mut stack = RESOLVING.try_with(Clone::clone).unwrap_or_default();
    assert!(!stack.contains(&key), "circular async provider dependency: {}", entry.name);
    stack.push(key);
    entry
        .value
        .get_or_init(|| {
            RESOLVING.scope(stack, async { (entry.factory)(binding.container(container)).await })
        })
        .await
        .clone()
}
