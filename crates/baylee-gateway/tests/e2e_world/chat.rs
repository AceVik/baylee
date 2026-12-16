//! Two signed-in guests, a real block and an observable coordinator socket.
use super::{
    Command, Event, GatewayIn, RealmOut, Socket, Uuid, VERSION, World, encounter::wait_for_status,
    http, payload, received, send,
};
use baylee_protocol::social::{SocialSettings, WhispersFrom};
use baylee_world_protocol::{ChatChannel, ChatMessage, Notice, wire};

const MARKER: &str = "private-adventure-chat-sentinel";

async fn grant(
    sender: &mut Socket,
    realm: &mut Socket,
    ids: [Uuid; 2],
    author: Uuid,
    channel: ChatChannel,
) -> RealmOut {
    send(
        sender,
        &Command::Chat {
            channel,
            text: MARKER.into(),
        },
    )
    .await;
    let envelope = payload(realm).await;
    assert!(
        !envelope
            .windows(MARKER.len())
            .any(|part| part == MARKER.as_bytes())
    );
    let GatewayIn::Chat {
        session,
        request,
        channel: audience,
    } = wire::decode(&envelope).unwrap()
    else {
        panic!("missing audience request")
    };
    assert_eq!(session, ids[0]);
    assert_eq!(channel, audience);
    let ack = RealmOut::Chat {
        session,
        request,
        author,
        recipients: ids.into(),
    };
    send(realm, &ack).await;
    ack
}

async fn speak(
    sender: &mut Socket,
    realm: &mut Socket,
    ids: [Uuid; 2],
    author: Uuid,
    channel: ChatChannel,
) -> ChatMessage {
    let ack = grant(sender, realm, ids, author, channel).await;
    let Event::Chat(echo) = received(sender).await else {
        panic!("missing echo")
    };
    assert!(
        echo.valid() && echo.text == MARKER && echo.channel == channel && echo.author == author
    );
    // This duplicate grant must never echo twice, even if a new send follows.
    send(realm, &ack).await;
    echo
}

fn set_whispers(w: &World, token: &str, whispers_from: WhispersFrom) {
    let settings = SocialSettings {
        whispers_from,
        ..Default::default()
    };
    let body = serde_json::to_string(&settings).unwrap();
    assert_eq!(
        http(
            w.gateway.port,
            "PUT",
            "/social/settings",
            Some(token),
            &body
        )
        .0,
        204
    );
}

#[tokio::test]
async fn audience_grants_are_single_use_and_blocks_apply_to_an_open_socket() {
    let w = World::with_logging("tungstenite=trace,baylee_gateway::world=debug");
    let (a, b) = (w.guest(), w.guest());
    let mut realm = w.upgrade("realm", VERSION, &w.realm).await.unwrap();
    send(&mut realm, &RealmOut::Ready(true)).await;
    wait_for_status(&w, &a, true).await;
    let mut sender = w.upgrade("ws", VERSION, &a).await.unwrap();
    let GatewayIn::Join {
        session: from,
        name,
        ..
    } = received(&mut realm).await
    else {
        panic!("missing sender")
    };
    let mut receiver = w.upgrade("ws", VERSION, &b).await.unwrap();
    let GatewayIn::Join { session: to, .. } = received(&mut realm).await else {
        panic!("missing receiver")
    };

    send(
        &mut sender,
        &Command::Chat {
            channel: ChatChannel::Zone,
            text: "two\nlines".into(),
        },
    )
    .await;
    assert!(matches!(
        received(&mut sender).await,
        Event::Notice(Notice::ChatInvalid)
    ));
    let author = Uuid::now_v7();
    let ids = [from, to];
    let echo = speak(&mut sender, &mut realm, ids, author, ChatChannel::Zone).await;
    assert_eq!(echo.name, name);
    assert!(matches!(received(&mut receiver).await, Event::Chat(message) if message == echo));
    let partner = Uuid::now_v7();
    let whisper = ChatChannel::Whisper(partner);
    let line = speak(&mut sender, &mut realm, ids, author, whisper).await;
    assert!(matches!(received(&mut receiver).await, Event::Chat(message) if message == line));

    set_whispers(&w, &b, WhispersFrom::Friends);
    grant(&mut sender, &mut realm, ids, author, whisper).await;
    assert!(matches!(
        received(&mut sender).await,
        Event::Notice(Notice::Unavailable)
    ));
    set_whispers(&w, &b, WhispersFrom::FriendsAndTables);

    let block = serde_json::json!({ "tag": echo.tag }).to_string();
    assert_eq!(
        http(w.gateway.port, "POST", "/social/blocks", Some(&b), &block).0,
        204
    );
    let second = speak(&mut sender, &mut realm, ids, author, ChatChannel::Party).await;
    assert_eq!(second.tag, echo.tag);
    // Blocks apply in the other direction as well. This reverses who sends.
    grant(
        &mut receiver,
        &mut realm,
        [to, from],
        partner,
        ChatChannel::Whisper(author),
    )
    .await;
    assert!(matches!(
        received(&mut receiver).await,
        Event::Notice(Notice::Unavailable)
    ));
    // The following acknowledgement fences both prior grants on the same link.
    send(
        &mut realm,
        &RealmOut::Player {
            session: to,
            event: Event::Create,
        },
    )
    .await;
    assert!(matches!(received(&mut receiver).await, Event::Create));
    assert!(!w.gateway.logs().contains(MARKER));
}
