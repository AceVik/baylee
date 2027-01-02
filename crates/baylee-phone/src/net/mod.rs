//! The sockets of a call: one for each own address worth trying, and a thread
//! at each that says when a datagram came.

mod own;
mod relay;

use std::io::ErrorKind;
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use baylee_call::wire::Place;
use socket2::SockRef;

pub(crate) use own::addresses;
pub use relay::{Closed, Dig, Tunnel};

use self::relay::{Brought, Relay};
use crate::desk::Word;

/// The longest datagram that is read whole. Ours stay below 1,300 bytes.
const LONGEST: usize = 2048;
/// How many may wait for the call's thread. More come only from somebody who
/// means no good, or to a machine that is asleep.
const WAITING: usize = 2048;
/// How soon a thread notices that its socket is no longer wanted.
const NOTICES: Duration = Duration::from_millis(200);
/// Bytes the system keeps for a socket: a whole large picture at once.
const ROOM: usize = 1 << 20;
/// What the packets ask of the network on their way: to go first, as voices
/// do.
const VOICE: u32 = 46 << 2;

/// A datagram that came.
pub(crate) struct Came {
    pub at: Instant,
    pub from: SocketAddr,
    pub to: SocketAddr,
    pub bytes: Vec<u8>,
    waiting: Arc<AtomicUsize>,
}

impl Drop for Came {
    fn drop(&mut self) {
        self.waiting.fetch_sub(1, Ordering::Relaxed);
    }
}

struct Own {
    address: SocketAddr,
    socket: Arc<UdpSocket>,
    over: Arc<AtomicBool>,
}

impl Drop for Own {
    fn drop(&mut self) {
        self.over.store(true, Ordering::Relaxed);
    }
}

/// What became of the own addresses.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Changed {
    /// One that was in use is no more.
    pub gone: bool,
    /// The new ones.
    pub new: Vec<(SocketAddr, Place)>,
}

/// The sockets, and the way through the server.
pub(crate) struct Net {
    own: Vec<Own>,
    relay: Option<Relay>,
    /// The other side may see the own addresses.
    direct: bool,
    /// What the line was told of the way through the server.
    told: Vec<(SocketAddr, Place)>,
    /// The voice goes through the server.
    relayed: bool,
    to: Sender<Word>,
    waiting: Arc<AtomicUsize>,
}

impl Net {
    pub(crate) fn new(to: Sender<Word>) -> Self {
        Self {
            own: Vec::new(),
            relay: None,
            direct: true,
            told: Vec::new(),
            relayed: false,
            to,
            waiting: Arc::default(),
        }
    }

    /// Whether the other side may see the own addresses, from the next call
    /// on.
    pub(crate) fn direct(&mut self, direct: bool) {
        self.direct = direct;
    }

    /// The server gave this place. `first` at exactly one of the two ends.
    pub(crate) fn relay(
        &mut self,
        now: Instant,
        place: central_api::call::relay::Place,
        dig: Option<Dig>,
        first: bool,
    ) {
        let back = (self.to.clone(), self.waiting.clone());
        self.relay = Some(Relay::new(place, dig, first, now, back));
    }

    /// Whether the voice goes through the server.
    pub(crate) fn relayed(&self) -> bool {
        self.relayed
    }

    /// All there are, for the call. It asks for them because it needs a way.
    pub(crate) fn places(&mut self, now: Instant) -> Vec<(SocketAddr, Place)> {
        if let Some(relay) = &mut self.relay {
            relay.hurry(now);
        }
        self.told = self.by_server();
        let all = self.own.iter().filter(|_| self.direct);
        let all = all.map(|own| (own.address, Place::Own));
        all.chain(self.told.iter().copied()).collect()
    }

    /// What is known through the server.
    fn by_server(&self) -> Vec<(SocketAddr, Place)> {
        let mut places = Vec::new();
        if let Some(relay) = self.relay.as_ref().filter(|relay| relay.joined()) {
            places.push((relay.own, Place::Server(relay.own)));
        }
        if let Some((own, outside)) = self.relay.as_ref().and_then(Relay::outside)
            && self.direct
        {
            places.push((outside, Place::Outside(own)));
        }
        places
    }

    /// When [`Net::tick`] has something to do.
    pub(crate) fn wait(&self) -> Option<Instant> {
        Some(self.relay.as_ref()?.asks())
    }

    /// It is `now`. Gives `false` when the server cannot be reached at the
    /// place it gave.
    pub(crate) fn tick(&mut self, now: Instant) -> bool {
        let Some(relay) = &mut self.relay else {
            return true;
        };
        let sockets: Vec<SocketAddr> = self.own.iter().map(|own| own.address).collect();
        relay.tick(now, &sockets, |from, to, bytes| {
            give(&self.own, from, to, bytes);
        })
    }

    /// What came, as the line is to see it, and the places that are new to
    /// it.
    pub(crate) fn came(&mut self, came: &mut Came) -> (bool, Vec<(SocketAddr, Place)>) {
        let Some(relay) = self.relay.as_mut().filter(|relay| relay.is(came.from)) else {
            return (self.direct && !relay::is_a_name(came.from), Vec::new());
        };
        match relay.read(came.at, came.to, &came.bytes) {
            Brought::Nothing => (false, Vec::new()),
            Brought::Packet(at) => {
                came.bytes.drain(..at);
                (came.from, came.to) = (relay.other, relay.own);
                (true, Vec::new())
            }
            Brought::Joined => {
                let mut new = self.by_server();
                new.retain(|place| !self.told.contains(place));
                self.told.extend(new.iter().copied());
                (false, new)
            }
        }
    }

    /// These are the own addresses now.
    pub(crate) fn renew(&mut self, now: Instant, all: &[IpAddr]) -> Changed {
        let before = self.own.len();
        self.own.retain(|own| all.contains(&own.address.ip()));
        let gone = self.own.len() < before;
        let mut new = Vec::new();
        for &address in all {
            if self.own.iter().any(|own| own.address.ip() == address) {
                continue;
            }
            if let Some(own) = self.open(address) {
                if self.direct {
                    new.push((own.address, Place::Own));
                }
                self.own.push(own);
            }
        }
        if let Some(relay) = self.relay.as_mut().filter(|_| gone || !new.is_empty()) {
            relay.anew(now);
        }
        Changed { gone, new }
    }

    fn open(&self, address: IpAddr) -> Option<Own> {
        let socket = UdpSocket::bind((address, 0)).ok()?;
        socket.set_read_timeout(Some(NOTICES)).ok()?;
        let with = SockRef::from(&socket);
        // These only help. Where the system refuses, it goes without.
        let _ = with.set_recv_buffer_size(ROOM);
        let _ = with.set_send_buffer_size(ROOM);
        let _ = match address {
            IpAddr::V4(_) => with.set_tos_v4(VOICE),
            // Windows has no such mark for IPv6; its
            // packets go as any other.
            #[cfg(not(windows))]
            IpAddr::V6(_) => with.set_tclass_v6(VOICE),
            #[cfg(windows)]
            IpAddr::V6(_) => Ok(()),
        };
        let address = socket.local_addr().ok()?;
        let own = Own {
            address,
            socket: Arc::new(socket),
            over: Arc::default(),
        };
        let (socket, over) = (own.socket.clone(), own.over.clone());
        let (to, waiting) = (self.to.clone(), self.waiting.clone());
        std::thread::Builder::new()
            .name("call net".into())
            .spawn(move || {
                crate::first::go();
                read(&socket, address, &over, &to, &waiting);
            })
            .ok()?;
        Some(own)
    }

    /// Sends a datagram. One that the system does not take is lost, as it
    /// could be on any way.
    pub(crate) fn send(&mut self, from: SocketAddr, to: SocketAddr, bytes: &[u8]) {
        let named = relay::is_a_name(from);
        // All but what looks for ways (RFC 7983).
        if bytes.first().is_some_and(|first| *first > 3) {
            self.relayed = named;
        }
        if !named && !relay::is_a_name(to) {
            give(&self.own, from, to, bytes);
        } else if let Some(relay) = &self.relay
            && (relay.own, relay.other) == (from, to)
        {
            relay.send(bytes, |from, to, bytes| give(&self.own, from, to, bytes));
        }
    }

    /// Closes all.
    pub(crate) fn close(&mut self) {
        self.own.clear();
        self.relay = None;
        self.told.clear();
        self.relayed = false;
    }
}

fn give(all: &[Own], from: SocketAddr, to: SocketAddr, bytes: &[u8]) {
    if let Some(own) = all.iter().find(|own| own.address == from) {
        let _ = own.socket.send_to(bytes, to);
    }
}

/// Whether one more may wait.
fn wait(waiting: &AtomicUsize) -> bool {
    let may = waiting.fetch_add(1, Ordering::Relaxed) < WAITING;
    if !may {
        waiting.fetch_sub(1, Ordering::Relaxed);
    }
    may
}

/// Reads until the socket is no longer wanted.
fn read(
    socket: &UdpSocket,
    address: SocketAddr,
    over: &AtomicBool,
    to: &Sender<Word>,
    waiting: &Arc<AtomicUsize>,
) {
    let mut room = [0; LONGEST];
    while !over.load(Ordering::Relaxed) {
        let (long, from) = match socket.recv_from(&mut room) {
            Ok(came) => came,
            Err(error) => {
                // A network that went away answers at once, each time; and
                // Windows tells here that nobody took an earlier packet.
                if !matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) {
                    std::thread::sleep(Duration::from_millis(5));
                }
                continue;
            }
        };
        let at = Instant::now();
        if long == LONGEST || !wait(waiting) {
            continue;
        }
        let came = Came {
            at,
            from,
            to: address,
            bytes: room[..long].to_vec(),
            waiting: waiting.clone(),
        };
        if to.send(Word::Came(came)).is_err() {
            return;
        }
    }
}
