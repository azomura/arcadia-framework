use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket};
use serde::de::DeserializeOwned;

use super::{WebSocketContext, WebSocketGateway, WebSocketServer};

pub(super) async fn websocket_session<G: WebSocketGateway>(
    mut socket: WebSocket, server: Arc<WebSocketServer<G>>, id: u64,
) {
    let mut receiver = server.hub.register(id);
    let context = WebSocketContext::new(id, server.container.request_scope(), server.hub.clone());
    server.gateway.on_connect(&context);

    loop {
        tokio::select! {
            incoming = socket.recv() => match incoming {
                None | Some(Ok(Message::Close(_))) => break,
                Some(Err(error)) => {
                    server.gateway.on_error(&context, error.to_string());
                    break;
                }
                Some(Ok(message)) => {
                    if handle_message(&mut socket, &server, &context, message).await.is_err() {
                        break;
                    }
                }
            },
            outgoing = receiver.recv() => match outgoing {
                Some(message) if !matches!(message, Message::Close(_)) => {
                    if socket.send(message).await.is_err() {
                        break;
                    }
                }
                Some(close) => {
                    let _ = socket.send(close).await;
                    break;
                }
                None => break,
            }
        }
    }

    server.hub.unregister(id);
    server.gateway.on_disconnect(&context);
}

async fn handle_message<G: WebSocketGateway>(
    socket: &mut WebSocket, server: &WebSocketServer<G>, context: &WebSocketContext,
    mut message: Message,
) -> Result<(), axum::Error> {
    if let Message::Ping(payload) = message {
        return socket.send(Message::Pong(payload)).await;
    }
    if !server.guards.iter().all(|guard| guard.can_activate(context, &message)) {
        return reject(socket, server, context, String::from("websocket guard rejected message"))
            .await;
    }
    for pipe in &server.pipes {
        message = match pipe.transform(message) {
            Ok(message) => message,
            Err(error) => return reject(socket, server, context, error).await,
        };
    }
    for interceptor in &server.interceptors {
        interceptor.before(context, &message);
    }
    if let Some(response) = server.gateway.on_message(message).await {
        for interceptor in server.interceptors.iter().rev() {
            interceptor.after(context, &response);
        }
        if let Err(error) = socket.send(response).await {
            server.gateway.on_error(context, error.to_string());
            return Err(error);
        }
    }
    Ok(())
}

async fn reject<G: WebSocketGateway>(
    socket: &mut WebSocket, server: &WebSocketServer<G>, context: &WebSocketContext, error: String,
) -> Result<(), axum::Error> {
    server.gateway.on_error(context, error.clone());
    if let Some(filter) = &server.filter
        && let Some(response) = filter.catch(context, error)
    {
        socket.send(response).await?;
    }
    Ok(())
}

pub struct JsonMessage<T>(pub T);

impl<T: DeserializeOwned> JsonMessage<T> {
    pub fn parse(message: Message) -> Result<Self, String> {
        match message {
            Message::Text(text) => serde_json::from_str(&text).map(Self).map_err(|e| e.to_string()),
            Message::Binary(bytes) => {
                serde_json::from_slice(&bytes).map(Self).map_err(|e| e.to_string())
            }
            _ => Err(String::from("message is not JSON text or binary")),
        }
    }
}
