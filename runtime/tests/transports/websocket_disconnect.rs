use std::{future::Future, pin::Pin, time::Duration};

use arcadia_framework::transports::{WebSocketContext, WebSocketGateway, WebSocketServer};
use axum::extract::ws::Message;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::mpsc,
    time::timeout,
};

#[derive(Clone)]
struct Gateway(mpsc::UnboundedSender<bool>);

impl WebSocketGateway for Gateway {
    fn on_connect(&self, context: &WebSocketContext) {
        context.hub().join("test", context.connection_id());
        self.0.send(true).unwrap();
    }

    fn on_message(&self, _: Message) -> Pin<Box<dyn Future<Output = Option<Message>> + Send>> {
        Box::pin(async { None })
    }

    fn on_disconnect(&self, _: &WebSocketContext) {
        self.0.send(false).unwrap();
    }
}

#[tokio::test]
async fn websocket_unregisters_when_the_tcp_connection_closes() {
    let (events, mut receiver) = mpsc::unbounded_channel();
    let server = WebSocketServer::new(Gateway(events));
    let hub = server.hub();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, server.router()).await });

    timeout(Duration::from_secs(5), async {
        let mut client = TcpStream::connect(address).await.unwrap();
        client
            .write_all(
                concat!(
                    "GET / HTTP/1.1\r\n",
                    "Host: localhost\r\n",
                    "Connection: Upgrade\r\n",
                    "Upgrade: websocket\r\n",
                    "Sec-WebSocket-Version: 13\r\n",
                    "Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n",
                )
                .as_bytes(),
            )
            .await
            .unwrap();
        let mut status = [0; 12];
        client.read_exact(&mut status).await.unwrap();
        assert_eq!(&status, b"HTTP/1.1 101");
        assert_eq!(receiver.recv().await, Some(true));
        assert_eq!(hub.connected(), 1);

        drop(client);
        assert_eq!(receiver.recv().await, Some(false));
        assert_eq!(hub.connected(), 0);
    })
    .await
    .unwrap();

    server.abort();
}
