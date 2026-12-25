//! What somebody on the network can try, against the program as it runs.

use crate::common::{Guest, Host, PATIENCE, next_frame, next_tell, soon};
use baylee_party_guest::{Outside, enter, look, prove};
use baylee_party_trust::host::HostKey;
use baylee_party_trust::tls;
use baylee_party_wire::door::{FromGuest, FromHost, HEAD, Standing, length};
use baylee_party_wire::host::Order;
use baylee_party_wire::limits::{
    ASKS, COMING_IN_PER_ADDRESS, KNOWN_PER_ADDRESS, OPENINGS, WRONG_PER_ADDRESS,
};
use baylee_party_wire::opening::{LENGTH, Opening, Place, Reply};
use baylee_party_wire::room::{Ask, Request};
use baylee_party_wire::table::ToTable;
use baylee_protocol::seatrate::KIB_RATE;
use futures_util::SinkExt as _;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;
use tokio_rustls::client::TlsStream;
use tokio_rustls::{TlsAcceptor, TlsConnector};
use tokio_tungstenite::tungstenite::Message as Frame;
use uuid::Uuid;

async fn tls_to(
    address: SocketAddr,
    config: Arc<tokio_rustls::rustls::ClientConfig>,
) -> TlsStream<TcpStream> {
    let stream = TcpStream::connect(address).await.unwrap();
    TlsConnector::from(config)
        .connect(tls::server_name(), stream)
        .await
        .unwrap()
}

/// Reads until the other side hangs up, however it does it.
async fn hung_up(stream: &mut (impl tokio::io::AsyncRead + Unpin)) -> Vec<u8> {
    let mut all = Vec::new();
    let mut some = [0; 1024];
    loop {
        match soon("hanging up", stream.read(&mut some)).await {
            Ok(0) | Err(_) => return all,
            Ok(read) => all.extend_from_slice(&some[..read]),
        }
    }
}

/// A table being played, the host on the first chair and the guest on the second.
async fn a_game(host: &mut Host, alva: &mut Guest, mira: &mut Guest) -> Uuid {
    host.order(Order::OpenTable { chairs: 2 }).await.unwrap();
    alva.see("a table", |party| party.tables.len() == 1).await;
    let table = alva.party.tables[0].id;
    alva.sit_with_a_deck(table, 0).await;
    mira.sit_with_a_deck(table, 1).await;
    host.order(Order::Start { table }).await.unwrap();
    table
}

/// The party still takes people: whatever was tried did nothing to it.
async fn still_open(host: &Host) {
    assert_eq!(look(host.address).await.unwrap().standing, Standing::Open);
}

#[tokio::test(flavor = "multi_thread")]
async fn bytes_that_are_no_handshake_get_no_answer_of_ours() {
    let host = Host::new().await;
    for bytes in [
        b"GET / HTTP/1.1\r\nHost: party.invalid\r\n\r\n".to_vec(),
        vec![0; 100_000],
        vec![255; 100_000],
        // A handshake record that promises more than it may hold.
        [vec![22, 3, 1, 255, 255], vec![1; 70_000]].concat(),
    ] {
        let mut stream = TcpStream::connect(host.address).await.unwrap();
        let _ = stream.write_all(&bytes).await;
        let answer = hung_up(&mut stream).await;
        // At most a TLS alert, never the name of a party.
        assert!(answer.len() <= 16, "{answer:?}");
    }
    still_open(&host).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn whoever_says_nothing_is_hung_up_on_and_holds_only_so_many_places() {
    let host = Host::new().await;
    let mut silent = Vec::new();
    for _ in 0..KNOWN_PER_ADDRESS {
        silent.push(TcpStream::connect(host.address).await.unwrap());
    }
    // Until the program has taken them all, another may still slip in.
    let refused = async {
        loop {
            let mut one = TcpStream::connect(host.address).await.unwrap();
            let closed = timeout(Duration::from_millis(500), one.read_u8()).await;
            if closed.is_ok() {
                break;
            }
        }
    };
    soon("a refusal", refused).await;
    for one in &mut silent {
        assert!(hung_up(one).await.is_empty());
    }
    still_open(&host).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_message_at_the_door_is_measured_before_it_is_read() {
    let host = Host::new().await;
    for head in [[1, 255, 255], [1, 2, 1], [1, 0, 0], [9, 0, 1]] {
        let mut stream = tls_to(host.address, tls::to_the_door()).await;
        let mut hello = [0; HEAD];
        stream.read_exact(&mut hello).await.unwrap();
        let mut body = vec![0; length(hello).unwrap()];
        stream.read_exact(&mut body).await.unwrap();
        stream.write_all(&head).await.unwrap();
        stream.write_all(&[7]).await.unwrap();
        assert!(hung_up(&mut stream).await.is_empty(), "{head:?}");
    }
    still_open(&host).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_proof_without_a_knock_and_a_knock_of_noise_open_nothing() {
    let host = Host::new().await;
    for message in [
        FromGuest::Proof {
            proof: vec![0; 64],
            name: "Mira".into(),
        },
        FromGuest::Knock(vec![3; 96]),
    ] {
        let mut stream = tls_to(host.address, tls::to_the_door()).await;
        stream.write_all(&message.write()).await.unwrap();
        let said = hung_up(&mut stream).await;
        let after = HEAD + length(said[..HEAD].try_into().unwrap()).unwrap();
        let end = &said[after..];
        assert!(
            end.is_empty()
                || end[0] == FromHost::Turned(baylee_party_wire::door::Turned::Closed).write()[0],
            "{end:?}"
        );
    }
    assert_eq!(host.themselves().await.party.people.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn five_wrong_codes_and_the_right_one_has_to_wait_too() {
    let mut host = Host::new().await;
    let ours = baylee_party::versions();
    for _ in 0..WRONG_PER_ADDRESS {
        let refused = prove(host.address, host.wrong_code(), "Mira", &ours).await;
        assert_eq!(refused.unwrap_err(), Outside::Code);
    }
    let refused = prove(host.address, host.code(), "Mira", &ours).await;
    assert!(
        matches!(refused, Err(Outside::Closed(Standing::Wait(1..=61)))),
        "{refused:?}"
    );
    // The host sees somebody typing wrong and gives them another code.
    host.order(Order::NewCode).await.unwrap();
    host.wait_for(|door| door.code.is_some()).await;
    host.guest("Mira").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_copies_everything_but_the_code_gets_neither_the_guest_nor_the_code() {
    // It shows the real party's hello with a key of its own and passes every
    // message on: the best a machine in the middle can do.
    let host = Host::new().await;
    let (real, key) = (host.address, HostKey::generate().unwrap());
    let middle = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = middle.local_addr().unwrap();
    tokio::spawn(async move {
        let (stream, _) = middle.accept().await.unwrap();
        let mut guest = TlsAcceptor::from(key.server_config())
            .accept(stream)
            .await
            .unwrap();
        let mut party = tls_to(real, tls::to_the_door()).await;
        let _ = tokio::io::copy_bidirectional(&mut guest, &mut party).await;
    });
    let ours = baylee_party::versions();
    let refused = prove(address, host.code(), "Mira", &ours).await;
    assert_eq!(refused.unwrap_err(), Outside::Code);
    assert_eq!(host.themselves().await.party.people.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_pass_is_shown_only_to_the_host_that_gave_it() {
    let host = Host::new().await;
    let mira = host.guest("Mira").await;
    let key = HostKey::generate().unwrap();
    let other = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = other.local_addr().unwrap();
    let heard = tokio::spawn(async move {
        let (stream, _) = other.accept().await.unwrap();
        // The guest breaks the handshake off before it says anything.
        TlsAcceptor::from(key.server_config())
            .accept(stream)
            .await
            .is_ok()
    });
    let refused = baylee_party_guest::enter(address, &mira.inside, Place::Room).await;
    assert_eq!(refused.map(drop).unwrap_err(), Outside::NoParty);
    assert!(!soon("the handshake", heard).await.unwrap());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_made_up_pass_opens_nothing_and_costs_no_reader() {
    let host = Host::new().await;
    let to_the_party = || tls_to(host.address, tls::to_the_party(host.inside.host));
    for place in [Place::Room, Place::Seat(uuid::Uuid::nil())] {
        let opening = Opening {
            pass: baylee_party_wire::door::Pass([9; 32]),
            place,
        };
        let mut stream = to_the_party().await;
        stream.write_all(&opening.write()).await.unwrap();
        assert_eq!(hung_up(&mut stream).await, [2]);
    }
    let mut stream = to_the_party().await;
    stream.write_all(&[255; LENGTH]).await.unwrap();
    assert!(hung_up(&mut stream).await.is_empty());
    still_open(&host).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_guest_who_floods_the_room_or_talks_nonsense_loses_their_own_connection() {
    let host = Host::new().await;
    let mut alva = host.themselves().await;
    let nonsense = [
        Frame::text("{"),
        Frame::text(r#"{"id":1,"ask":{"remove":{"person":1}}}"#),
        Frame::text(r#"{"id":1,"ask":{"lock":{}}}"#),
        Frame::binary(vec![1, 2, 3]),
        Frame::text("[".repeat(200_000)),
        Frame::text("x".repeat(400_000)),
    ];
    for frame in nonsense {
        let mut mira = crate::common::Guest::enter(host.address, host.inside.clone()).await;
        let _ = mira.room.send(frame).await;
        while next_tell(&mut mira.room).await.is_some() {}
    }
    drop(alva.room);
    let mut mira = host.guest("Mira").await;
    let request = Request {
        id: 1,
        ask: baylee_party_wire::room::Ask::Stand {
            table: uuid::Uuid::nil(),
        },
    }
    .write();
    for _ in 0..3 * ASKS {
        if mira.room.send(Frame::text(request.clone())).await.is_err() {
            break;
        }
    }
    let mut answers = 0;
    while let Some(tell) = next_tell(&mut mira.room).await {
        answers += u32::from(!matches!(tell, baylee_party_wire::room::Tell::Party(_)));
    }
    assert!(answers <= 2 * ASKS, "{answers}");
    // Everybody else is served, and so are they when they come back.
    alva = host.themselves().await;
    alva.see("both", |party| party.people.len() == 2).await;
    crate::common::Guest::enter(host.address, mira.inside).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_player_who_does_not_read_is_cut_off_and_the_table_goes_on() {
    let mut host = Host::new().await;
    let mut alva = host.themselves().await;
    let mut mira = host.guest("Mira").await;
    let table = a_game(&mut host, &mut alva, &mut mira).await;
    let mut deaf = mira.seat(table).await.unwrap();
    for _ in 0..4 {
        deaf.send(Frame::binary(b"flood".to_vec())).await.unwrap();
    }
    let mut seat = alva.seat(table).await.unwrap();
    seat.send(Frame::binary(b"still here".to_vec()))
        .await
        .unwrap();
    assert_eq!(next_frame(&mut seat).await.unwrap(), b"still here");
    // What had been sent arrives, and then nothing more.
    let mut frames = 0;
    while next_frame(&mut deaf).await.is_some() {
        frames += 1;
    }
    assert!(frames < 32, "{frames}");
    // A frame past the limit ends the connection it came on.
    let mut seat = mira.seat(table).await.unwrap();
    let _ = seat.send(Frame::binary(vec![0; 65 * 1024])).await;
    assert_eq!(next_frame(&mut seat).await, None);
    mira.seat(table).await.unwrap();
    assert!(timeout(PATIENCE, alva.seat(table)).await.unwrap().is_ok());
}

#[tokio::test(flavor = "multi_thread")]
async fn whoever_reads_nothing_cannot_stay_by_asking_for_more() {
    let mut host = Host::new().await;
    let mut alva = host.themselves().await;
    let mut mira = host.guest("Mira").await;
    let table = a_game(&mut host, &mut alva, &mut mira).await;
    let mut deaf = mira.seat(table).await.unwrap();
    // More than the way to them holds, so that writing it never ends.
    for _ in 0..4 {
        deaf.send(Frame::binary(b"flood".to_vec())).await.unwrap();
    }
    // They are never silent, and never read a byte.
    soon("being hung up on", async {
        while deaf.send(Frame::Ping(Vec::new().into())).await.is_ok() {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    })
    .await;
    let mut seat = mira.seat(table).await.unwrap();
    seat.send(Frame::binary(b"back".to_vec())).await.unwrap();
    assert_eq!(next_frame(&mut seat).await.unwrap(), b"back");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_guest_who_comes_again_and_again_does_not_keep_the_table_busy() {
    let mut host = Host::new().await;
    let mut alva = host.themselves().await;
    let mut mira = host.guest("Mira").await;
    let table = a_game(&mut host, &mut alva, &mut mira).await;
    let started = Instant::now();
    let mut refused = 0;
    for _ in 0..5 * OPENINGS {
        refused += u32::from(mira.seat(table).await.is_err());
    }
    let since = u32::try_from(started.elapsed().as_secs()).unwrap();
    let attached = host.told.lock().unwrap()[0]
        .iter()
        .filter(|said| matches!(said, ToTable::Attached { seat: 1 }))
        .count();
    assert!(attached <= (OPENINGS + since + 1) as usize, "{attached}");
    assert!(refused > 0);
    // Everybody is welcome a moment later. Here they share an address, and so
    // what it may do; on a network each has their own.
    for guest in [&alva, &mira] {
        soon("coming back", async {
            while Box::pin(guest.seat(table)).await.is_err() {
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        })
        .await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_message_in_endless_pieces_is_read_at_a_players_pace() {
    let host = Host::new().await;
    let mut alva = host.themselves().await;
    let mira = host.guest("Mira").await;
    let mut stream = tls_to(host.address, tls::to_the_party(mira.inside.host)).await;
    let room = Opening {
        pass: mira.inside.pass,
        place: Place::Room,
    };
    stream.write_all(&room.write()).await.unwrap();
    assert_eq!(stream.read_u8().await.unwrap(), Reply::Come.write());
    let hello = b"GET / HTTP/1.1\r\nHost: party.invalid\r\nConnection: Upgrade\r\n\
        Upgrade: websocket\r\nSec-WebSocket-Version: 13\r\n\
        Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n";
    stream.write_all(hello).await.unwrap();
    let mut welcome = Vec::new();
    while !welcome.ends_with(b"\r\n\r\n") {
        welcome.push(stream.read_u8().await.unwrap());
    }
    assert!(welcome.starts_with(b"HTTP/1.1 101 "));
    // The first piece of a text, then empty ones, masked with nothing.
    stream.write_all(&[1, 128, 0, 0, 0, 0]).await.unwrap();
    let empty = [0, 128, 0, 0, 0, 0].repeat(4096);
    let flood = async |stream: &mut TlsStream<TcpStream>, time| {
        let (started, mut sent) = (Instant::now(), 0);
        while started.elapsed() < time {
            // Never refused: they are read, only later.
            stream.write_all(&empty).await.unwrap();
            sent += empty.len();
        }
        sent
    };
    // The burst, and all that the way between them holds.
    flood(&mut stream, Duration::from_secs(4)).await;
    let sent = flood(&mut stream, Duration::from_secs(4)).await;
    // Twice the pace, for a reader that catches up after a pause, and what the
    // way between them may still have grown by: a system widens a connection's
    // buffers while it is used, by megabytes on a busy machine. Read without a
    // pace, it would be many times that.
    let way = 4 * 1024 * 1024;
    assert!(sent <= 2 * 4 * KIB_RATE as usize * 1024 + way, "{sent}");
    let ready = alva.ask(Ask::Ready {
        table: Uuid::nil(),
        ready: true,
    });
    assert!(ready.await.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn whoever_proves_the_code_and_never_comes_holds_two_places_at_most() {
    let host = Host::new().await;
    let ours = baylee_party::versions();
    let mut passes = Vec::new();
    for _ in 0..COMING_IN_PER_ADDRESS + 2 {
        let inside = prove(host.address, host.code(), "Mira", &ours).await;
        passes.push(inside.unwrap());
    }
    let late = passes.split_off(passes.len() - COMING_IN_PER_ADDRESS);
    for inside in passes {
        let refused = enter(host.address, &inside, Place::Room).await;
        assert!(matches!(refused, Err(Outside::Unknown)));
    }
    for inside in late {
        Guest::enter(host.address, inside).await;
    }
    // The host comes last to their own party, and is still its host.
    let alva = host.themselves().await;
    assert_eq!(alva.party.people.len(), 1 + COMING_IN_PER_ADDRESS);
}
