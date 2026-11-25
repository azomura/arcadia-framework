use std::{
    cell::RefCell,
    sync::{Arc, Weak},
};

use super::{Container, Entry, Provider, Registry};
use crate::Scope;

#[derive(Clone)]
enum Origin {
    Local,
    Imported(Arc<Registry>),
    Inherited(Weak<Registry>),
}

pub(super) struct Binding<T> {
    pub(super) value: Arc<T>,
    origin: Origin,
}

impl<T> Clone for Binding<T> {
    fn clone(&self) -> Self {
        Self { value: self.value.clone(), origin: self.origin.clone() }
    }
}

impl<T> Binding<T> {
    pub(super) fn local(value: T) -> Self {
        Self { value: Arc::new(value), origin: Origin::Local }
    }

    pub(super) fn imported(&self, registry: &Arc<Registry>) -> Self {
        self.with_origin(|| Origin::Imported(registry.clone()))
    }

    pub(super) fn inherited(&self, registry: &Arc<Registry>) -> Self {
        self.with_origin(|| Origin::Inherited(Arc::downgrade(registry)))
    }

    fn with_origin(&self, local: impl FnOnce() -> Origin) -> Self {
        let origin = match &self.origin {
            Origin::Local => local(),
            origin => origin.clone(),
        };
        Self { value: self.value.clone(), origin }
    }

    pub(super) fn container(&self, caller: &Container) -> Container {
        let registry = match &self.origin {
            Origin::Local => caller.registry.clone(),
            Origin::Imported(registry) => registry.clone(),
            Origin::Inherited(registry) => {
                registry.upgrade().unwrap_or_else(|| caller.registry.clone())
            }
        };
        Container { registry, requests: caller.requests.clone() }
    }
}

type ResolutionStack = Vec<(usize, &'static str)>;

thread_local! {
    static RESOLVING: RefCell<ResolutionStack> = const { RefCell::new(Vec::new()) };
}

pub(super) fn resolve_entry(caller: &Container, binding: &Binding<Entry>) -> Provider {
    let entry = &binding.value;
    let key = Arc::as_ptr(entry) as usize;
    let _resolution = Resolution::enter(key, entry.name);
    let container = binding.container(caller);
    match entry.scope {
        Scope::Singleton => {
            let mut value = entry.singleton.lock().unwrap();
            value.get_or_insert_with(|| (entry.factory)(&container)).clone()
        }
        Scope::Transient => (entry.factory)(&container),
        Scope::Request => request(&container, key, entry),
    }
}

fn request(container: &Container, key: usize, entry: &Arc<Entry>) -> Provider {
    if let Some((_, value)) = container.requests.lock().unwrap().get(&key).cloned() {
        return value;
    }
    let provider = (entry.factory)(container);
    container.requests.lock().unwrap().entry(key).or_insert((entry.clone(), provider)).1.clone()
}

struct Resolution;

impl Resolution {
    fn enter(key: usize, name: &'static str) -> Self {
        RESOLVING.with(|stack| {
            let mut stack = stack.borrow_mut();
            if let Some(index) = stack.iter().position(|(current, _)| *current == key) {
                let mut cycle = stack[index..].iter().map(|(_, name)| *name).collect::<Vec<_>>();
                cycle.push(name);
                panic!("circular provider dependency: {}", cycle.join(" -> "));
            }
            stack.push((key, name));
        });
        Self
    }
}

impl Drop for Resolution {
    fn drop(&mut self) {
        RESOLVING.with(|stack| {
            stack.borrow_mut().pop();
        });
    }
}
