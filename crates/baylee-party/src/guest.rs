//! Connections: who knocks, who comes in, and their frames.
//!
//! A connection starts as a stranger's. It has ten seconds and one of a few
//! places until it has shown the code or a pass, and until then the only
//! readers its bytes reach are TLS and the two fixed forms of
//! `baylee_party_wire::{door, opening}`.

use crate::party::{Entry, Event, Trying};
use crate::queue::Queue;
use crate::strangers::Stranger;
use baylee_metered::{Metered, Pace};
use baylee_party_trust::tls::Line;
use baylee_party_wire::door::{self, FromGuest, FromHost, Standing, Turned};
use baylee_party_wire::limits::{
    ASK_ALIVE, ASK_BYTES, ASKS, ASKS_IN, SEAT_FRAME_BYTES, SILENCE, STRANGER_TIME,
};
use baylee_party_wire::opening::{self, Opening, Reply};
use baylee_party_wire::room::Request;
use baylee_party_wire::table::{Message as TableMessage, ToTable};
use baylee_protocol::seatrate::{Allowance, BURST, KIB_BURST, KIB_RATE, RATE};
use futures_util::{Sink, SinkExt as _, Stream, StreamExt as _};
use std::net::IpAddr;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, oneshot};
use tokio::time::timeout;
use tokio_rustls::TlsAcceptor;
use tokio_rustls::server::TlsStream;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::protocol::{
    CloseFrame, WebSocketConfig, frame::coding::CloseCode,
};
use tokio_tungstenite::tungstenite::{Error, Message};

/// Whatever a guest sends, as at a gateway's seat.
const PACE: Pace = Pace::new(KIB_RATE, KIB_BURST);

/// How long a guest has to take the last words and hang up.
const PARTING: Duration = Duration::from_secs(1);

/// How long what still waits for them may take once nothing more comes. Without
/// an end to it whoever reads nothing would stay for good.
const LAST_WORDS: Duration = Duration::from_secs(5);

type Tls = TlsStream<TcpStream>;

/// Serves one connection to its end.
pub(crate) async fn serve(
    stream: TcpStream,
    from: IpAddr,
    acceptor: TlsAcceptor,
    events: mpsc::Sender<Event>,
    stranger: Stranger,
) {
    let entered = timeout(STRANGER_TIME, enter(stream, from, acceptor, &events)).await;
    drop(stranger);
    if let Ok(Some((socket, entry))) = entered {
        attend(socket, &entry, &events).await;
    }
}

/// Everything a stranger can do. `Some`: they showed a pass and are inside.
async fn enter(
    stream: TcpStream,
    from: IpAddr,
    acceptor: TlsAcceptor,
    events: &mpsc::Sender<Event>,
) -> Option<(WebSocketStream<Metered<Tls>>, Entry)> {
    let mut stream = acceptor.accept(stream).await.ok()?;
    match Line::agreed(stream.get_ref().1.alpn_protocol()) {
        Some(Line::Door) => {
            let _ = at_the_door(&mut stream, from, events).await;
            let _ = stream.shutdown().await;
            None
        }
        Some(Line::Party) => {
            let mut opening = [0; opening::LENGTH];
            stream.read_exact(&mut opening).await.ok()?;
            let opening = Opening::read(&opening).ok()?;
            let entry = ask(events, |reply| Event::Open {
                from,
                opening,
                reply,
            })
            .await?;
            let reply = entry.as_ref().err().copied().unwrap_or(Reply::Come);
            stream.write_all(&[reply.write()]).await.ok()?;
            stream.flush().await.ok()?;
            let Ok(entry) = entry else {
                let _ = stream.shutdown().await;
                return None;
            };
            let most = if entry.seat.is_some() {
                SEAT_FRAME_BYTES
            } else {
                ASK_BYTES
            };
            let config = WebSocketConfig::default()
                .max_message_size(Some(most))
                .max_frame_size(Some(most))
                .read_buffer_size(8 * 1024);
            let socket = tokio_tungstenite::accept_async_with_config(
                Metered::new(stream, PACE),
                Some(config),
            )
            .await
            .ok()?;
            Some((socket, entry))
        }
        None => None,
    }
}

/// Asks the party something. `None` when there is no party any more.
async fn ask<T>(
    events: &mpsc::Sender<Event>,
    question: impl FnOnce(oneshot::Sender<T>) -> Event,
) -> Option<T> {
    let (reply, answer) = oneshot::channel();
    events.send(question(reply)).await.ok()?;
    answer.await.ok()
}

/// The code exchange, from the host's side.
async fn at_the_door(stream: &mut Tls, from: IpAddr, events: &mpsc::Sender<Event>) -> Option<()> {
    let hello = ask(events, |reply| Event::Greet { from, reply }).await?;
    let open = hello.standing == Standing::Open;
    say(stream, &FromHost::Hello(hello)).await?;
    if !open {
        return None;
    }
    let FromGuest::Knock(knock) = hear(stream).await? else {
        return None;
    };
    let trying = ask(events, |reply| Event::Knock { from, knock, reply }).await?;
    let Some(Trying {
        round,
        pending,
        answer,
    }) = trying
    else {
        return say(stream, &FromHost::Turned(Turned::Closed)).await;
    };
    say(stream, &FromHost::Answer(answer)).await?;
    let FromGuest::Proof { proof, name } = hear(stream).await? else {
        return None;
    };
    if pending.admit(&proof).is_err() {
        return say(stream, &FromHost::Turned(Turned::Code)).await;
    }
    let admitted = ask(events, |reply| Event::Proven {
        from,
        round,
        name,
        reply,
    })
    .await?;
    let last = match admitted {
        Ok((person, pass)) => FromHost::Admitted { person, pass },
        Err(why) => FromHost::Turned(why),
    };
    say(stream, &last).await
}

async fn say(stream: &mut Tls, message: &FromHost) -> Option<()> {
    stream.write_all(&message.write()).await.ok()?;
    stream.flush().await.ok()
}

async fn hear(stream: &mut Tls) -> Option<FromGuest> {
    let mut head = [0; door::HEAD];
    stream.read_exact(&mut head).await.ok()?;
    let mut body = vec![0; door::length(head).ok()?];
    stream.read_exact(&mut body).await.ok()?;
    FromGuest::read(head[0], &body).ok()
}

/// One guest's room or seat until either side ends it.
async fn attend(
    socket: WebSocketStream<Metered<Tls>>,
    entry: &Entry,
    events: &mpsc::Sender<Event>,
) {
    let (mut sink, mut stream) = socket.split();
    let overdue = async {
        entry.queue.ended().await;
        tokio::time::sleep(LAST_WORDS).await;
    };
    // Both at once: a guest who does not read can still be heard, and the
    // other way round.
    let why = tokio::select! {
        why = hear_all(&mut stream, entry, events) => why,
        _ = say_all(&mut sink, &entry.queue, entry.seat.is_some()) => None,
        () = overdue => None,
    };
    let parting = async {
        let _ = sink.send(Message::Close(why)).await;
        // Their goodbye: closing on unread bytes could take ours from them.
        while let Some(Ok(_)) = stream.next().await {}
    };
    let _ = timeout(PARTING, parting).await;
    if let Ok(mut socket) = sink.reunite(stream) {
        let _ = timeout(PARTING, socket.get_mut().shutdown()).await;
    }
}

fn hung_up(why: &'static str) -> CloseFrame {
    CloseFrame {
        code: CloseCode::Policy,
        reason: why.into(),
    }
}

/// Reads until the guest is gone, silent, or does what no client of ours does.
async fn hear_all(
    stream: &mut (impl Stream<Item = Result<Message, Error>> + Unpin),
    entry: &Entry,
    events: &mpsc::Sender<Event>,
) -> Option<CloseFrame> {
    let opened = Instant::now();
    let mut asks = Allowance::every(opened, ASKS_IN / ASKS, ASKS);
    let mut frames = Allowance::new(opened, RATE, BURST);
    loop {
        let message = match timeout(SILENCE, stream.next()).await {
            Err(_) => return Some(hung_up("silent")),
            Ok(None | Some(Err(_))) => return None,
            Ok(Some(Ok(message))) => message,
        };
        let now = Instant::now();
        let within = if matches!(message, Message::Text(_)) {
            asks.admit(now)
        } else {
            // Asking whether somebody is there is no request, but not free.
            frames.admit(now)
        };
        if !within {
            return Some(hung_up("too many frames"));
        }
        match (message, &entry.seat) {
            (Message::Ping(_) | Message::Pong(_), _) => {}
            (Message::Close(_), _) => return None,
            (Message::Binary(frame), Some((seat, table))) => {
                let frame = TableMessage::<ToTable>::Frame {
                    seat: *seat,
                    frame: frame.into(),
                };
                if table.send(frame).await.is_err() {
                    // The game is over. What it said last is still being
                    // written, and that ends this connection.
                    return std::future::pending().await;
                }
            }
            (Message::Text(text), None) => {
                let Ok(request) = Request::read(&text) else {
                    return Some(hung_up("not a request"));
                };
                let connection = entry.connection;
                events
                    .send(Event::Asked {
                        connection,
                        request,
                    })
                    .await
                    .ok()?;
            }
            _ => return Some(hung_up("not a frame of this place")),
        }
    }
}

/// Writes what the party has for them, and asks whether they are still there.
async fn say_all(
    sink: &mut (impl Sink<Message, Error = Error> + Unpin),
    queue: &Queue,
    seat: bool,
) -> Result<(), Error> {
    let mut alive = tokio::time::interval(ASK_ALIVE);
    alive.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        let message = tokio::select! {
            next = queue.next() => match next {
                None => return Ok(()),
                Some(bytes) if seat => Message::binary(bytes),
                Some(bytes) => Message::text(String::from_utf8(bytes).unwrap_or_default()),
            },
            _ = alive.tick() => Message::Ping(Vec::new().into()),
        };
        sink.send(message).await?;
    }
}
