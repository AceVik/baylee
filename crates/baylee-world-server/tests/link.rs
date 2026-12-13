//! Control messages travel on real, bounded, authenticated sockets.

use baylee_world_protocol::{MAX_FRAME, VERSION, WorkerDown};
use baylee_world_server::{Endpoint, Error};
use futures_util::{SinkExt, StreamExt};
use std::time::Duration;
use tokio::{net::TcpListener, time::timeout};
use tokio_tungstenite::{accept_async, tungstenite::Message};

fn route() -> String {
    format!("/world/worker?version={VERSION}")
}

#[test]
fn restrict_origins_service_paths_and_authorization_values() {
    let token = "x".repeat(32);
    for origin in [
        "http://127.0.0.1:28766",
        "ws://[::1]:28766",
        "wss://example.test",
        "https://example.test/",
    ] {
        assert!(Endpoint::new(origin, &route(), &token).is_ok());
    }
    for origin in [
        "ws://localhost",
        "http://example.test",
        "ws://192.0.2.1:90",
        "https://person@example.test",
        "ws://[::]",
        "https://example.test/?other=1",
        "wss://example.test/#other",
        "wss://example.test/public",
        "file:///world",
        "wss://bad\n.example.test",
    ] {
        assert!(matches!(
            Endpoint::new(origin, &route(), &token),
            Err(Error::Origin)
        ));
    }
    for path in [
        "/world/ws?version=1",
        "//other.test",
        "/world/worker?version=1&token=",
        "/world/realm",
    ] {
        assert!(matches!(
            Endpoint::new("wss://gateway.test", path, &token),
            Err(Error::Origin)
        ));
    }
    for bad in [
        "x".repeat(31),
        "x".repeat(513),
        format!("{token}\r\n"),
        format!(" {token}"),
    ] {
        assert!(matches!(
            Endpoint::new("https://gateway.test", &route(), &bad),
            Err(Error::Credential)
        ));
    }
}

async fn listener() -> (TcpListener, Endpoint) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("ws://{}", listener.local_addr().unwrap());
    let endpoint = Endpoint::new(&origin, &route(), &"x".repeat(32)).unwrap();
    (listener, endpoint)
}

#[tokio::test]
async fn cancelled_receives_preserve_the_link_and_answer_pings() {
    let (listener, endpoint) = listener().await;
    let (observed, cancel) = tokio::sync::oneshot::channel();
    let peer = async {
        let mut peer = accept_async(listener.accept().await.unwrap().0)
            .await
            .unwrap();
        peer.send(Message::Ping(vec![0, 7].into())).await.unwrap();
        let pong = peer.next().await.unwrap().unwrap();
        assert_eq!(pong, Message::Pong(vec![0, 7].into()));
        observed.send(()).unwrap();
        peer
    };
    let client = async {
        let mut link = endpoint.connect().await.unwrap();
        tokio::select! {
            done = cancel => done.unwrap(),
            _ = link.recv::<WorkerDown>() => panic!("read returned before any JSON was sent"),
        }
        link
    };
    let (mut client, mut peer) = Box::pin(timeout(Duration::from_secs(3), async {
        tokio::join!(client, peer)
    }))
    .await
    .unwrap();
    peer.send(Message::Text(
        serde_json::to_string(&WorkerDown::Heartbeat)
            .unwrap()
            .into(),
    ))
    .await
    .unwrap();
    assert_eq!(
        client.recv::<WorkerDown>().await.unwrap(),
        WorkerDown::Heartbeat
    );
    assert_eq!(client.send(&"a".repeat(MAX_FRAME)).await, Err(Error::Frame));
}

#[tokio::test]
async fn reject_binary_malformed_and_oversized_input_without_echo() {
    for data in [
        Message::Binary(vec![1].into()),
        Message::Text("bad".into()),
        Message::Text("0".repeat(MAX_FRAME + 1).into()),
    ] {
        let (listener, endpoint) = listener().await;
        let peer = async {
            let mut socket = accept_async(listener.accept().await.unwrap().0)
                .await
                .unwrap();
            let _ = socket.send(data).await;
        };
        let client = async {
            let mut client = endpoint.connect().await.unwrap();
            assert_eq!(client.recv::<WorkerDown>().await, Err(Error::Frame));
        };
        timeout(Duration::from_secs(3), async { tokio::join!(peer, client) })
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn refuse_redirect_without_replaying_authorization() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let (listener, endpoint) = listener().await;
    let peer = async {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut request = Vec::new();
        while !request.ends_with(b"\r\n\r\n") {
            request.push(stream.read_u8().await.unwrap());
            assert!(request.len() < 2048);
        }
        let location = format!(
            "ws://{}/world/worker?version={VERSION}",
            listener.local_addr().unwrap()
        );
        stream.write_all(format!("HTTP/1.1 307 Temporary Redirect\r\nLocation: {location}\r\nContent-Length: 0\r\n\r\n").as_bytes()).await.unwrap();
    };
    let client = async {
        assert!(matches!(endpoint.connect().await, Err(Error::Refused(307))));
    };
    timeout(Duration::from_secs(3), async { tokio::join!(peer, client) })
        .await
        .unwrap();
}
