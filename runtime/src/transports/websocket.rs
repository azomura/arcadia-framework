use std::{
    future::Future,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use axum::{
    Router,
    extract::{WebSocketUpgrade, ws::Message},
    routing::get,
};

use super::{RoomHub, WebSocketContext, session::websocket_session};
use crate::Container;

pub trait WebSocketGateway: Clone + Send + Sync + 'static {
    fn on_connect(&self, _: &WebSocketContext) {}
    fn on_message(&self, message: Message)
    -> Pin<Box<dyn Future<Output = Option<Message>> + Send>>;
    fn on_disconnect(&self, _: &WebSocketContext) {}
    fn on_error(&self, _: &WebSocketContext, _: String) {}
}

pub trait WebSocketGuard: Send + Sync {
    fn can_activate(&self, context: &WebSocketContext, message: &Message) -> bool;
}
pub trait WebSocketPipe: Send + Sync {
    fn transform(&self, message: Message) -> Result<Message, String>;
}
pub trait WebSocketInterceptor: Send + Sync {
    fn before(&self, _: &WebSocketContext, _: &Message) {}
    fn after(&self, _: &WebSocketContext, _: &Message) {}
}
pub trait WebSocketFilter: Send + Sync {
    fn catch(&self, context: &WebSocketContext, error: String) -> Option<Message>;
}

pub struct WebSocketServer<G> {
    pub(super) gateway: G,
    pub(super) guards: Vec<Arc<dyn WebSocketGuard>>,
    pub(super) pipes: Vec<Arc<dyn WebSocketPipe>>,
    pub(super) interceptors: Vec<Arc<dyn WebSocketInterceptor>>,
    pub(super) filter: Option<Arc<dyn WebSocketFilter>>,
    pub(super) hub: RoomHub,
    pub(super) container: Container,
}

impl<G: WebSocketGateway> WebSocketServer<G> {
    pub fn new(gateway: G) -> Self {
        Self {
            gateway,
            guards: Vec::new(),
            pipes: Vec::new(),
            interceptors: Vec::new(),
            filter: None,
            hub: RoomHub::new(),
            container: Container::new(),
        }
    }
    pub fn guard(mut self, guard: impl WebSocketGuard + 'static) -> Self {
        self.guards.push(Arc::new(guard));
        self
    }
    pub fn pipe(mut self, pipe: impl WebSocketPipe + 'static) -> Self {
        self.pipes.push(Arc::new(pipe));
        self
    }
    pub fn interceptor(mut self, interceptor: impl WebSocketInterceptor + 'static) -> Self {
        self.interceptors.push(Arc::new(interceptor));
        self
    }
    pub fn filter(mut self, filter: impl WebSocketFilter + 'static) -> Self {
        self.filter = Some(Arc::new(filter));
        self
    }
    pub fn hub(&self) -> RoomHub {
        self.hub.clone()
    }
    pub fn close_all(&self) -> usize {
        self.hub.close_all()
    }
    pub fn router(self) -> Router {
        websocket_router_with(self)
    }
}

pub fn websocket_router<G: WebSocketGateway>(gateway: G) -> Router {
    WebSocketServer::new(gateway).router()
}
pub fn websocket_router_with<G: WebSocketGateway>(server: WebSocketServer<G>) -> Router {
    let server = Arc::new(server);
    Router::new().route(
        "/",
        get(move |upgrade: WebSocketUpgrade| {
            let server = Arc::clone(&server);
            async move {
                let id = NEXT_CONNECTION_ID.fetch_add(1, Ordering::Relaxed);
                upgrade.on_upgrade(move |socket| websocket_session(socket, server, id))
            }
        }),
    )
}

static NEXT_CONNECTION_ID: AtomicU64 = AtomicU64::new(1);
