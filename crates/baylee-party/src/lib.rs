//! The program of a LAN party: the small server beside its host's client.
//!
//! It is the only part of a party that listens, and it knows no card and no
//! rule. Each table's game is a process of its own (`baylee-engine-local
//! table`) that never sees the network, so a fault in the rules is not a fault
//! at the network, and one table's end is not the party's.
//!
//! The host's client starts it, orders over its standard input and reads what
//! happens from its standard output. It ends when that client does. What only
//! the host may do exists nowhere but on that pipe.
//!
//! What a guest and a client see is in `docs/lan-party.md`.

#![forbid(unsafe_code)]

mod engine;
mod guesses;
mod guest;
mod metered;
mod party;
mod people;
mod pipe;
mod queue;
mod reach;
mod strangers;
mod tables;

pub use engine::{Engines, Program, Started};

use baylee_party_trust::host::HostKey;
use baylee_party_wire::door::Turned;
use baylee_party_wire::host::{self, Begin, Failure, FromParty, News, Reach};
use baylee_party_wire::{Versions, text};
use baylee_protocol::names;
use baylee_worker::Limits;
use party::{Event, Party, Start};
use queue::Queue;
use reach::{Listeners, Network};
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;
use strangers::Strangers;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinSet;
use tokio_rustls::TlsAcceptor;

/// What may wait for the host's client. A client this far behind has stopped.
const NEWS_WAITING: usize = 64 * 1024 * 1024;

/// What may happen before the party has looked at it. Whoever adds more waits.
const EVENTS: usize = 64;

/// How often the networks are looked at. They change when somebody moves.
const LOOK_AROUND: Duration = Duration::from_secs(5);

/// How long everybody together has to take the last words.
const GOODBYE: Duration = Duration::from_secs(3);

/// Why there was no party.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Stopped {
    /// The client said nothing a party begins with.
    #[error("no party was asked for")]
    NoBegin,
    /// The client was told why.
    #[error("the party could not begin: {0:?}")]
    Failed(Failure),
}

/// Which client this program works for: the one it was built with.
#[must_use]
pub fn versions() -> Versions {
    Versions::new(baylee_build::VERSION, baylee_view::VIEW_VERSION)
}

/// Runs one party for the client at the other end of `input` and `output`,
/// until it ends the party or is gone.
///
/// # Errors
/// [`Stopped`] when there never was a party.
pub async fn run(
    mut input: impl AsyncRead + Send + Unpin + 'static,
    output: impl AsyncWrite + Send + Unpin + 'static,
    engines: impl Engines,
) -> Result<(), Stopped> {
    let begin = pipe::read(&mut input, host::MESSAGE_BYTES)
        .await
        .ok()
        .and_then(|begin| host::read::<Begin>(&begin).ok())
        .ok_or(Stopped::NoBegin)?;
    let news = Queue::new(NEWS_WAITING);
    let writer = tokio::spawn(pipe::pour(news.clone(), output));
    let ran = begun(begin, input, news.clone(), engines).await;
    if let Err(Stopped::Failed(why)) = ran
        && let Ok(failed) = FromParty::News(News::Failed(why)).write()
    {
        news.put(failed);
    }
    news.finish();
    let _ = tokio::time::timeout(GOODBYE, writer).await;
    ran
}

async fn begun(
    begin: Begin,
    input: impl AsyncRead + Send + Unpin + 'static,
    news: Queue,
    engines: impl Engines,
) -> Result<(), Stopped> {
    if !begin.versions.same(&versions()) {
        return Err(Stopped::Failed(Failure::Versions));
    }
    let name = names::group_name(&begin.name)
        .ok()
        .filter(|name| name.len() <= text::PARTY_BYTES)
        .ok_or(Stopped::Failed(Failure::Name))?;
    let key = HostKey::generate().map_err(|_| Stopped::Failed(Failure::Internal))?;
    let listeners = Listeners::open(begin.reach, begin.port).map_err(Stopped::Failed)?;
    let port = listeners
        .port()
        .map_err(|_| Stopped::Failed(Failure::Internal))?;
    let around = look_around(begin.reach, port).await;
    if around.addresses.is_empty() {
        return Err(Stopped::Failed(Failure::NoNetwork));
    }
    let (own, networks) = watch::channel(around.own);
    let acceptor = TlsAcceptor::from(key.server_config());
    let (events, happened) = mpsc::channel(EVENTS);
    let (gone, went) = mpsc::unbounded_channel();
    let (party, pass) = Party::new(
        Start {
            versions: versions(),
            name,
            key: Arc::new(key),
            addresses: around.addresses,
            engines,
            limits: Limits::default(),
            news,
        },
        &begin.host,
        events.clone(),
        gone,
    )
    .map_err(|why| {
        Stopped::Failed(match why {
            Turned::Name => Failure::Name,
            Turned::Code | Turned::Closed => Failure::Internal,
        })
    })?;
    let (close, closed) = oneshot::channel();
    let orders = tokio::spawn(hear_orders(input, events.clone()));
    let watched = tokio::spawn(watch_networks(begin.reach, port, own, events.clone()));
    let crowd = tokio::spawn(receive(listeners, networks, acceptor, events, closed));
    party.run(port, pass, happened, went).await;
    orders.abort();
    watched.abort();
    let _ = close.send(());
    let _ = crowd.await;
    Ok(())
}

/// Where this computer is, for the listener and for the screen.
struct Around {
    own: Vec<Network>,
    addresses: Vec<SocketAddr>,
}

async fn look_around(reach: Reach, port: u16) -> Around {
    match reach {
        Reach::Computer => Around {
            own: Vec::new(),
            addresses: vec![(Ipv4Addr::LOCALHOST, port).into()],
        },
        Reach::Network => {
            let (own, preferred) =
                tokio::task::spawn_blocking(|| (reach::networks(), reach::preferred()))
                    .await
                    .unwrap_or_default();
            let addresses = reach::shown(&own, preferred, port);
            Around { own, addresses }
        }
    }
}

/// Notices a cable pulled or another network joined while the party is open.
async fn watch_networks(
    reach: Reach,
    port: u16,
    own: watch::Sender<Vec<Network>>,
    events: mpsc::Sender<Event>,
) {
    if reach == Reach::Computer {
        return;
    }
    let mut shown = Vec::new();
    loop {
        tokio::time::sleep(LOOK_AROUND).await;
        let around = look_around(reach, port).await;
        own.send_if_modified(|own| {
            let changed = *own != around.own;
            *own = around.own;
            changed
        });
        if around.addresses != shown {
            shown.clone_from(&around.addresses);
            let moved = Event::Moved(around.addresses);
            if events.send(moved).await.is_err() {
                return;
            }
        }
    }
}

/// Reads the host's orders. The end of the pipe is the end of the party.
async fn hear_orders(mut input: impl AsyncRead + Unpin, events: mpsc::Sender<Event>) {
    while let Ok(order) = pipe::read(&mut input, host::MESSAGE_BYTES).await {
        let Ok(order) = host::read(&order) else { break };
        if events.send(Event::Ordered(order)).await.is_err() {
            return;
        }
    }
    let _ = events.send(Event::ClientGone).await;
}

/// Takes connections until the party is over, then lets everybody hear so.
async fn receive(
    listeners: Listeners,
    networks: watch::Receiver<Vec<Network>>,
    acceptor: TlsAcceptor,
    events: mpsc::Sender<Event>,
    mut closed: oneshot::Receiver<()>,
) {
    let strangers = Strangers::default();
    let mut crowd = JoinSet::new();
    loop {
        let accepted = tokio::select! {
            _ = &mut closed => break,
            Some(_) = crowd.join_next() => continue,
            accepted = listeners.accept() => accepted,
        };
        let Ok((stream, from)) = accepted else {
            // Out of file handles, mostly. Others may give theirs back.
            tokio::time::sleep(Duration::from_millis(100)).await;
            continue;
        };
        let from = from.ip();
        if !reach::admits(from, &networks.borrow()) {
            continue;
        }
        let Some(stranger) = strangers.enter(from) else {
            continue;
        };
        if !reach::keep_to_ourselves(&stream) {
            continue;
        }
        let _ = stream.set_nodelay(true);
        crowd.spawn(guest::serve(
            stream,
            from,
            acceptor.clone(),
            events.clone(),
            stranger,
        ));
    }
    drop(listeners);
    let _ = tokio::time::timeout(GOODBYE, async {
        while crowd.join_next().await.is_some() {}
    })
    .await;
    crowd.shutdown().await;
}
