use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
};

use axum::extract::ws::Message;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

use crate::Container;

#[derive(Clone, Default)]
pub struct RoomHub {
    connections: Arc<Mutex<HashMap<u64, UnboundedSender<Message>>>>,
    rooms: Arc<Mutex<HashMap<String, HashSet<u64>>>>,
}

impl RoomHub {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register(&self, connection_id: u64) -> tokio::sync::mpsc::UnboundedReceiver<Message> {
        let (sender, receiver) = unbounded_channel();
        self.connections.lock().unwrap().insert(connection_id, sender);
        receiver
    }
    pub fn unregister(&self, connection_id: u64) {
        self.connections.lock().unwrap().remove(&connection_id);
        self.rooms.lock().unwrap().values_mut().for_each(|connections| {
            connections.remove(&connection_id);
        });
    }
    pub fn connected(&self) -> usize {
        self.connections.lock().unwrap().len()
    }
    pub fn join(&self, room: impl Into<String>, connection_id: u64) {
        self.rooms.lock().unwrap().entry(room.into()).or_default().insert(connection_id);
    }
    pub fn leave(&self, room: &str, connection_id: u64) {
        if let Some(connections) = self.rooms.lock().unwrap().get_mut(room) {
            connections.remove(&connection_id);
        }
    }
    pub fn broadcast(&self, room: &str, message: Message) -> usize {
        let ids = self.rooms.lock().unwrap().get(room).cloned().unwrap_or_default();
        let connections = self.connections.lock().unwrap();
        ids.into_iter()
            .filter(|id| connections.get(id).is_some_and(|tx| tx.send(message.clone()).is_ok()))
            .count()
    }
    pub fn close_all(&self) -> usize {
        let connections = self.connections.lock().unwrap();
        connections.values().filter(|tx| tx.send(Message::Close(None)).is_ok()).count()
    }
}

#[derive(Clone)]
pub struct WebSocketContext {
    connection_id: u64,
    container: Container,
    hub: RoomHub,
}

impl WebSocketContext {
    pub fn connection_id(&self) -> u64 {
        self.connection_id
    }
    pub fn container(&self) -> &Container {
        &self.container
    }
    pub fn hub(&self) -> &RoomHub {
        &self.hub
    }
    pub fn new_for_test(connection_id: u64) -> Self {
        Self::new(connection_id, Container::new(), RoomHub::new())
    }

    pub(super) fn new(connection_id: u64, container: Container, hub: RoomHub) -> Self {
        Self { connection_id, container, hub }
    }
}
