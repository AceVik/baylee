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
pub use relay::{Closed, Dig, Door, Enter, Seat, Tunnel};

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
/// How long the line looks for a way before the next gateway is asked, too. The
/// other end may not reach the one that this end does.
pub(crate) const FURTHER: Duration = Duration::from_secs(3);
/// The gateways of a call at once: the two it has, and one from before that it
/// still goes over.
const GATEWAYS: usize = 3;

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

/// The sockets, and the ways over gateways.
pub(crate) struct Net {
    own: Vec<Own>,
    /// Those the call may go over, the best first.
    relays: Vec<Relay>,
    /// When the last of them was asked.
    entered: Option<Instant>,
    /// Which call this is: what a gateway says for an earlier one is late.
    turn: u64,
    /// The other side may see the own addresses.
    direct: bool,
    /// What the line was told of the ways over gateways.
    told: Vec<(SocketAddr, Place)>,
    /// The own end at the gateway the voice goes over, if it does.
    over: Option<SocketAddr>,
    to: Sender<Word>,
    waiting: Arc<AtomicUsize>,
}

impl Net {
    pub(crate) fn new(to: Sender<Word>) -> Self {
        Self {
            own: Vec::new(),
            relays: Vec::new(),
            entered: None,
            turn: 0,
            direct: true,
            told: Vec::new(),
            over: None,
            to,
            waiting: Arc::default(),
        }
    }

    /// Whether the other side may see the own addresses, from the next call
    /// on.
    pub(crate) fn direct(&mut self, direct: bool) {
        self.direct = direct;
    }

    /// The call may go over these, the best first. `first` at exactly one of
    /// the two ends. Without any, those before stay.
    pub(crate) fn doors(&mut self, now: Instant, doors: Vec<Door>, first: bool) {
        if doors.is_empty() {
            return;
        }
        let mut before = std::mem::take(&mut self.relays);
        for door in doors {
            let known = before.iter().position(|one| one.gateway() == door.gateway);
            let relay = if let Some(known) = known {
                let mut relay = before.swap_remove(known);
                relay.named(door);
                // A place that is there is prolonged by the new word.
                if relay.has_place() {
                    relay.enter(self.turn);
                }
                relay
            } else {
                let back = (self.to.clone(), self.waiting.clone());
                Relay::new(door, first, now, back)
            };
            self.relays.push(relay);
        }
        before.retain(|relay| relay.joined() && !relay.is_vain());
        self.relays.append(&mut before);
        self.relays.truncate(GATEWAYS);
    }

    /// What a gateway answered to who asked it for a place.
    pub(crate) fn entered(&mut self, now: Instant, turn: u64, gateway: &str, seat: Option<Seat>) {
        let mut relays = self.relays.iter_mut();
        if let Some(relay) = relays.find(|relay| turn == self.turn && relay.gateway() == gateway) {
            relay.entered(now, seat);
        }
    }

    /// Whether the voice goes over a gateway.
    pub(crate) fn relayed(&self) -> bool {
        self.over.is_some()
    }

    /// The gateway the call goes over, or could.
    pub(crate) fn at(&self) -> Option<String> {
        let mut relays = self.relays.iter();
        let over = relays.find(|relay| Some(relay.own) == self.over);
        let over = over.or_else(|| self.relays.iter().find(|relay| relay.joined()));
        over.map(|relay| relay.gateway().to_owned())
    }

    /// Whether there is a gateway that may still lead somewhere.
    pub(crate) fn hopes(&self) -> bool {
        self.relays.iter().any(|relay| !relay.is_vain())
    }

    /// All there are, for the call. It asks for them because it needs a way.
    pub(crate) fn places(&mut self, now: Instant) -> Vec<(SocketAddr, Place)> {
        for relay in &mut self.relays {
            relay.hurry(now);
        }
        self.told = self.by_gateway();
        let all = self.own.iter().filter(|_| self.direct);
        let all = all.map(|own| (own.address, Place::Own));
        all.chain(self.told.iter().copied()).collect()
    }

    /// What is known through the gateways.
    fn by_gateway(&self) -> Vec<(SocketAddr, Place)> {
        let mut places = Vec::new();
        for relay in &self.relays {
            if relay.joined() {
                places.push((relay.own, Place::Server(relay.own)));
            }
            if let Some((own, outside)) = relay.outside().filter(|_| self.direct)
                && !places.iter().any(|(known, _)| *known == outside)
            {
                places.push((outside, Place::Outside(own)));
            }
        }
        places
    }

    /// When the next gateway is asked, for a line that `seeks` a way.
    fn late(&self, seeks: Option<Instant>) -> Option<Instant> {
        let shut = self.relays.iter().any(Relay::is_shut);
        let (entered, seeks) = self.entered.filter(|_| shut).zip(seeks)?;
        Some(seeks.max(entered + FURTHER))
    }

    /// When [`Net::tick`] has something to do. A line without a way `seeks`
    /// one, and from then on over more than one gateway.
    pub(crate) fn wait(&self, seeks: Option<Instant>) -> Option<Instant> {
        let hellos = self.relays.iter().filter_map(Relay::asks);
        hellos.chain(self.late(seeks)).min()
    }

    /// It is `now`.
    pub(crate) fn tick(&mut self, now: Instant, seeks: Option<Instant>) {
        let sockets: Vec<SocketAddr> = self.own.iter().map(|own| own.address).collect();
        for relay in &mut self.relays {
            relay.tick(now, &sockets, |from, to, bytes| {
                give(&self.own, from, to, bytes);
            });
        }
        // Who found a better way lets a place that ran out go.
        if seeks.is_none() && !self.relayed() {
            self.relays.retain(|relay| !relay.is_vain());
        }
        // The first gateway is asked at once, and the next one when those
        // before lead nowhere or the line still has no way.
        let mut asked = self.relays.iter().filter(|relay| !relay.is_shut());
        let late = self.late(seeks).is_some_and(|late| late <= now);
        if (asked.all(Relay::is_vain) || late)
            && let Some(next) = self.relays.iter_mut().find(|relay| relay.is_shut())
        {
            next.enter(self.turn);
            self.entered = Some(now);
        }
    }

    /// What came, as the line is to see it, and the places that are new to
    /// it.
    pub(crate) fn came(&mut self, came: &mut Came) -> (bool, Vec<(SocketAddr, Place)>) {
        let mut by_relay = false;
        for relay in &mut self.relays {
            if !relay.is(came.from) {
                continue;
            }
            by_relay = true;
            match relay.read(came.at, came.to, &came.bytes) {
                Brought::Nothing => {}
                Brought::Packet(at) => {
                    came.bytes.drain(..at);
                    (came.from, came.to) = (relay.other, relay.own);
                    return (true, Vec::new());
                }
                Brought::Joined => {
                    let mut new = self.by_gateway();
                    new.retain(|place| !self.told.contains(place));
                    self.told.extend(new.iter().copied());
                    return (false, new);
                }
            }
        }
        let ours = !by_relay && self.direct && !relay::is_a_name(came.from);
        (ours, Vec::new())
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
        if gone || !new.is_empty() {
            for relay in &mut self.relays {
                relay.anew(now);
            }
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
            self.over = named.then_some(from);
        }
        let mut relays = self.relays.iter();
        if !named && !relay::is_a_name(to) {
            give(&self.own, from, to, bytes);
        } else if let Some(relay) = relays.find(|relay| (relay.own, relay.other) == (from, to)) {
            relay.send(bytes, |from, to, bytes| give(&self.own, from, to, bytes));
        }
    }

    /// Closes all.
    pub(crate) fn close(&mut self) {
        self.own.clear();
        self.relays.clear();
        self.entered = None;
        self.turn += 1;
        self.told.clear();
        self.over = None;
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
