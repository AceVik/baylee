use super::*;
use futures_util::{SinkExt as _, StreamExt as _};
use serde_json::json;
use tokio_tungstenite::tungstenite::Message;

#[tokio::test]
async fn unexpected_second_queued_ticket_ends_supervision() {
    let template = json!({"fence":{"match_id":uuid::Uuid::now_v7().into_bytes(),"generation":0},
        "game":uuid::Uuid::now_v7().into_bytes(),"seat":1,"ticket":"b".repeat(64)});
    let original = serde_json::from_value(template.clone()).unwrap();
    let (_queued, closed) = refresh_pipe(&original, move || {
        Ok(Some(serde_json::from_value(template.clone()).unwrap()))
    })
    .unwrap();
    tokio::time::timeout(Duration::from_secs(2), closed)
        .await
        .unwrap()
        .unwrap();
}

#[tokio::test]
async fn reconnects_to_the_same_central_socket_with_a_fresh_single_use_ticket() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let game = uuid::Uuid::now_v7();
    let match_id = uuid::Uuid::now_v7();
    let handoff = |digit: &str| -> ModelHandoff {
        serde_json::from_value(json!({
            "fence":{"match_id":match_id.into_bytes(),"generation":0},
            "game":game.into_bytes(),"seat":1,"ticket":digit.repeat(64),
        }))
        .unwrap()
    };
    let first = handoff("a");
    let second = handoff("b");
    assert!(valid(&first) && valid(&second));
    let mut invalid = handoff("a");
    invalid.fence.generation = 1;
    assert!(
        !valid(&invalid),
        "a replicated fence needs a different transport"
    );

    let server = tokio::spawn(async move {
        for token in ["a".repeat(64), "b".repeat(64)] {
            let (stream, _) = listener.accept().await.unwrap();
            // Tungstenite fixes the error type of its handshake callback.
            #[allow(clippy::result_large_err)]
            let verify_route =
                |request: &tokio_tungstenite::tungstenite::handshake::server::Request, response| {
                    assert_eq!(request.uri().path(), "/v1/ranked/socket");
                    assert!(request.headers().get("authorization").is_none());
                    Ok(response)
                };
            let mut socket = tokio_tungstenite::accept_hdr_async(stream, verify_route)
                .await
                .unwrap();
            assert_eq!(
                socket.next().await.unwrap().unwrap(),
                Message::Binary(token.into_bytes().into())
            );
            socket.send(Message::Close(None)).await.unwrap();
        }
    });
    let (send, tickets) = mpsc::channel(1);
    let mut link = RankedTransport {
        origin,
        initial: Some(first),
        tickets,
        window: Window::Unknown,
        dials: 0,
    };
    let mut socket = link.connect().await.unwrap().unwrap();
    assert!(matches!(socket.next().await, Some(Ok(Message::Close(_)))));
    send.send(second).await.unwrap();
    let mut socket = link.connect().await.unwrap().unwrap();
    assert!(matches!(socket.next().await, Some(Ok(Message::Close(_)))));
    assert_eq!(link.dials(), 2);
    server.await.unwrap();
}
