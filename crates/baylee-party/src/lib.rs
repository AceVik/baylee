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
//! What a guest and a client see is in `docs/play/lan-party.md`.

#![forbid(unsafe_code)]

mod engine;
mod guesses;
mod guest;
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
use baylee_protocol::seatrate::Allowance;
use baylee_worker::Limits;
use party::{Event, Party, Start};
use queue::Queue;
use reach::{Door, Network};
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use strangers::{Strangers, TooMany};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinSet;
use tokio_rustls::TlsAcceptor;

/// What may wait for the host's client. A client this far behind has stopped.
const NEWS_WAITING: usize = 64 * 1024 * 1024;

/// What may happen before the party has looked at it. Whoever adds more waits.
const EVENTS: usize = 64;

/// How often the networks are looked at. They change when somebody moves.
const LOOK_AROUND: Duration = Duration::from_secs(5);

/// How often addresses that count for nothing any more are deleted.
const TIDY: Duration = Duration::from_secs(30);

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
    reach::allowed(begin.reach).map_err(Stopped::Failed)?;
    let name = names::group_name(&begin.name)
        .ok()
        .filter(|name| name.len() <= text::PARTY_BYTES)
        .ok_or(Stopped::Failed(Failure::Name))?;
    let key = HostKey::generate().map_err(|_| Stopped::Failed(Failure::Internal))?;
    let own = Door::of_this_computer(begin.port).map_err(|_| Stopped::Failed(Failure::Port))?;
    let port = own.port().map_err(|_| Stopped::Failed(Failure::Internal))?;
    let networks = look_around(begin.reach).await;
    if begin.reach == Reach::Network && networks.is_empty() {
        return Err(Stopped::Failed(Failure::NoNetwork));
    }
    let (wanted, want) = watch::channel(None);
    let strangers = Strangers::new(Instant::now());
    let acceptor = TlsAcceptor::from(key.server_config());
    let (events, happened) = mpsc::channel(EVENTS);
    let (gone, went) = mpsc::unbounded_channel();
    let (party, pass) = Party::new(
        Start {
            versions: versions(),
            name,
            key: Arc::new(key),
            networks: networks.clone(),
            wanted,
            strangers: strangers.clone(),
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
    let watched = tokio::spawn(watch_networks(begin.reach, networks, events.clone()));
    let tidied = tokio::spawn(tidy(strangers.clone()));
    let doors = Doors {
        own,
        outside: None,
        want,
        port,
    };
    let crowd = tokio::spawn(receive(doors, strangers, acceptor, events, closed));
    party.run(port, pass, happened, went).await;
    orders.abort();
    watched.abort();
    tidied.abort();
    let _ = close.send(());
    let _ = crowd.await;
    Ok(())
}

/// The networks this computer is on, as far as this party has to do with them.
async fn look_around(reach: Reach) -> Vec<Network> {
    match reach {
        Reach::Computer => Vec::new(),
        Reach::Network => tokio::task::spawn_blocking(reach::networks)
            .await
            .unwrap_or_default(),
    }
}

/// Notices a cable pulled or another network joined while the party is open.
async fn watch_networks(reach: Reach, mut last: Vec<Network>, events: mpsc::Sender<Event>) {
    if reach == Reach::Computer {
        return;
    }
    loop {
        tokio::time::sleep(LOOK_AROUND).await;
        let networks = look_around(reach).await;
        if networks != last {
            last.clone_from(&networks);
            if events.send(Event::Moved(networks)).await.is_err() {
                return;
            }
        }
    }
}

/// Forgets who left on time, also when nobody knocks.
async fn tidy(strangers: Strangers) {
    loop {
        tokio::time::sleep(TIDY).await;
        strangers.tidy(Instant::now());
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

/// Where the party listens: always for this computer, whose host plays along,
/// and on the network it is on.
struct Doors {
    own: Door,
    outside: Option<Door>,
    want: watch::Receiver<Option<Network>>,
    port: u16,
}

/// What a door brings.
enum Next {
    /// Somebody who may be there.
    Come(TcpStream, IpAddr),
    /// Nobody this time.
    Nobody,
    /// The party is heard somewhere else now, or nowhere.
    Heard(Option<Network>),
}

impl Doors {
    async fn next(&mut self) -> Next {
        let outside = async {
            match &self.outside {
                Some(door) => door.accept().await,
                None => std::future::pending().await,
            }
        };
        let missing = self.outside.is_none() && self.want.borrow().is_some();
        let accepted = tokio::select! {
            // The party is over soon if nobody wants anything any more.
            Ok(()) = self.want.changed() => return self.open(),
            // The address was not free, or not there yet.
            () = tokio::time::sleep(LOOK_AROUND), if missing => return self.open(),
            accepted = self.own.accept() => accepted,
            accepted = outside => accepted,
        };
        match accepted {
            Ok(Some((stream, from))) => Next::Come(stream, from),
            Ok(None) => Next::Nobody,
            Err(error) if reach::left(&error) => Next::Nobody,
            Err(_) => {
                // Out of file handles, mostly. Others may give theirs back.
                tokio::time::sleep(Duration::from_millis(100)).await;
                Next::Nobody
            }
        }
    }

    /// Listens where the party is wanted, and nowhere else.
    fn open(&mut self) -> Next {
        let network = self.want.borrow_and_update().clone();
        self.outside = None;
        let door =
            network.map(|network| Door::of(network.clone(), self.port).map(|it| (it, network)));
        let heard = match door {
            Some(Ok((door, network))) => {
                self.outside = Some(door);
                Some(network)
            }
            Some(Err(_)) | None => None,
        };
        Next::Heard(heard)
    }
}

/// Takes connections until the party is over, then lets everybody hear so.
async fn receive(
    mut doors: Doors,
    strangers: Strangers,
    acceptor: TlsAcceptor,
    events: mpsc::Sender<Event>,
    mut closed: oneshot::Receiver<()>,
) {
    let mut crowd = JoinSet::new();
    let mut told = Allowance::every(Instant::now(), LOOK_AROUND, 1);
    loop {
        let next = tokio::select! {
            _ = &mut closed => break,
            Some(_) = crowd.join_next() => continue,
            next = doors.next() => next,
        };
        let (stream, from) = match next {
            Next::Come(stream, from) => (stream, from),
            Next::Nobody => continue,
            Next::Heard(network) => {
                let _ = events.send(Event::Heard(network)).await;
                continue;
            }
        };
        let stranger = match strangers.enter(from, Instant::now()) {
            Ok(stranger) => stranger,
            Err(TooMany::OfTheirs) => continue,
            Err(TooMany::Crowded) => {
                // A word for the host now and then, never as often as they come.
                if told.admit(Instant::now()) {
                    let _ = events.try_send(Event::Crowded);
                }
                continue;
            }
        };
        let _ = stream.set_nodelay(true);
        crowd.spawn(guest::serve(
            stream,
            from,
            acceptor.clone(),
            events.clone(),
            stranger,
        ));
    }
    drop(doors);
    let _ = tokio::time::timeout(GOODBYE, async {
        while crowd.join_next().await.is_some() {}
    })
    .await;
    crowd.shutdown().await;
}
