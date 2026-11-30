use std::{
    collections::HashMap,
    future::Future,
    pin::Pin,
    sync::{Arc, Mutex},
};

use axum::{Json, Router, routing::post};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub type TransportFuture = Pin<Box<dyn Future<Output = Value> + Send>>;
type RpcHandler = Arc<dyn Fn(Value) -> TransportFuture + Send + Sync>;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct RpcRequest {
    pub pattern: String,
    pub payload: Value,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct RpcResponse {
    pub payload: Value,
}

#[derive(Clone, Default)]
pub struct MicroserviceRouter {
    handlers: Arc<Mutex<HashMap<String, RpcHandler>>>,
}

impl MicroserviceRouter {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register<F, Fut>(&self, pattern: impl Into<String>, handler: F)
    where
        F: Fn(Value) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Value> + Send + 'static,
    {
        self.handlers
            .lock()
            .unwrap()
            .insert(pattern.into(), Arc::new(move |payload| Box::pin(handler(payload))));
    }
    pub async fn dispatch(&self, request: RpcRequest) -> Option<RpcResponse> {
        let handler = self.handlers.lock().unwrap().get(&request.pattern).cloned()?;
        Some(RpcResponse { payload: handler(request.payload).await })
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct GraphqlRequest {
    pub query: String,
    #[serde(default)]
    pub variables: Value,
}
pub trait GraphqlSchema: Clone + Send + Sync + 'static {
    fn execute(&self, request: GraphqlRequest) -> Pin<Box<dyn Future<Output = Value> + Send>>;
}
pub fn graphql_router<S: GraphqlSchema>(schema: S) -> Router {
    Router::new().route(
        "/",
        post(move |Json(request): Json<GraphqlRequest>| {
            let schema = schema.clone();
            async move { Json(json!({ "data": schema.execute(request).await })) }
        }),
    )
}
