//! The way over a gateway, for two that do not reach each other, and for
//! whoever does not want to be seen.
//!
//! The line knows each gateway as one more pair of addresses. They are taken
//! from a range where nobody lives (RFC 3849), made from the gateway's name so
//! that both ends mean the same one by them, and stay within the call: what is
//! meant for the other's is packed into the relay's frames, and what the relay
//! brings seems to come from there.

use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender};
use std::time::{Duration, Instant};

use central_api::call::relay::{HELLO_EVERY, HELLO_RETRY, Heard, Key, MAX_FRAME, Side};

use super::{Came, wait};
use crate::desk::Word;

/// How long a way to the relay may stay silent before the next one is tried,
/// once the relay was there, and so long at most before that.
const PATIENT: Duration = Duration::from_secs(3);
/// How long each way is tried in the first round, each time longer in the
/// next ones: a network without datagrams should not be noticed.
const BRIEF: Duration = Duration::from_secs(1);
/// The ways there are: the older internet, the newer one, and the tunnel.
const WAYS: u32 = 3;
/// How many frames may wait to go through a tunnel. More would only be late.
const QUEUE: usize = 64;
/// How many frames a tunnel brings before it looks whether something is to be
/// sent, or nobody wants it any more.
const TURN: usize = 64;
/// How soon a tunnel looks at both its ends.
const TURNS: Duration = Duration::from_millis(2);

/// A way for frames where no datagrams get through: the relay's web socket.
pub trait Tunnel: Send {
    /// Sends a frame.
    fn send(&mut self, frame: &[u8]);
    /// A frame that came, if there is one.
    ///
    /// # Errors
    ///
    /// When the tunnel is closed.
    fn heard(&mut self) -> Result<Option<Vec<u8>>, Closed>;
}

/// A tunnel is no more.
#[derive(Clone, Copy, Debug)]
pub struct Closed;

/// Opens the tunnel to a gateway. It may take its time.
pub type Dig = Arc<dyn Fn() -> Result<Box<dyn Tunnel>, Closed> + Send + Sync>;

/// Asks a gateway for a place, or prolongs the one with this number. It may
/// take its time. None is no place.
pub type Enter = Arc<dyn Fn(Option<u64>) -> Option<Seat> + Send + Sync>;

/// A gateway the call may go over.
#[derive(Clone)]
pub struct Door {
    /// Its name, which is the same for both ends.
    pub gateway: String,
    /// Asks it for a place.
    pub enter: Enter,
    /// For a network without datagrams.
    pub dig: Dig,
}

/// A place at a gateway.
pub struct Seat {
    /// The place's number. The one that was asked for again is still the same
    /// place, and [`Seat::side`] is not needed.
    pub number: u64,
    /// This end at the relay.
    pub side: Side,
    /// Where it takes datagrams.
    pub udp: Vec<SocketAddr>,
}

/// How frames get to the relay.
enum Via {
    /// From this socket to that address.
    Datagrams(SocketAddr, SocketAddr),
    Tunnel(SyncSender<Vec<u8>>),
}

/// How it stands with a gateway.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stand {
    /// Nobody asked it yet.
    Shut,
    /// It is asked.
    Asked,
    /// It answered, or an earlier place there is still good.
    Open,
    /// It gave no place, or is not reached at it.
    Vain,
}

pub(super) struct Relay {
    door: Door,
    stand: Stand,
    seat: Option<Seat>,
    /// This end and the other, as the line knows them.
    pub own: SocketAddr,
    pub other: SocketAddr,
    via: Option<Via>,
    /// How many ways were tried in vain since the last that worked.
    tried: u32,
    /// When to say hello again.
    asks: Instant,
    /// Since when no hello was answered.
    since: Option<Instant>,
    /// No hello goes out before this.
    quiet: Instant,
    joined: bool,
    /// What the relay said of a socket: how the outside sees it.
    outside: Option<(SocketAddr, SocketAddr)>,
    to: Sender<Word>,
    waiting: Arc<AtomicUsize>,
}

/// What a frame came to.
pub(super) enum Brought {
    Nothing,
    /// A datagram of the other end, so many bytes into the frame.
    Packet(usize),
    /// The way is there.
    Joined,
}

/// The two ends at this gateway, as both know them.
fn ends(gateway: &str) -> [SocketAddr; 2] {
    let name = Key::of(gateway.as_bytes()).echo(b"baylee call");
    [1, 2].map(|end| {
        let mut ip = [0; 16];
        ip[..4].copy_from_slice(&[0x20, 0x01, 0x0d, 0xb8]);
        ip[4..12].copy_from_slice(&name);
        ip[15] = end;
        SocketAddr::from((Ipv6Addr::from(ip), 40_000))
    })
}

impl Relay {
    /// `first` at exactly one of the two ends.
    pub(super) fn new(
        door: Door,
        first: bool,
        now: Instant,
        (to, waiting): (Sender<Word>, Arc<AtomicUsize>),
    ) -> Self {
        let [mut own, mut other] = ends(&door.gateway);
        if !first {
            std::mem::swap(&mut own, &mut other);
        }
        Self {
            door,
            stand: Stand::Shut,
            seat: None,
            own,
            other,
            via: None,
            tried: 0,
            asks: now,
            since: None,
            quiet: now,
            joined: false,
            outside: None,
            to,
            waiting,
        }
    }

    pub(super) fn gateway(&self) -> &str {
        &self.door.gateway
    }

    /// Central named it once more, with a word that holds longer.
    pub(super) fn named(&mut self, door: Door) {
        self.door = door;
        if self.stand == Stand::Vain {
            self.stand = Stand::Shut;
        }
    }

    /// It gave a place, which may be over by now.
    pub(super) fn has_place(&self) -> bool {
        self.seat.is_some()
    }

    /// Nobody asked it since it was named.
    pub(super) fn is_shut(&self) -> bool {
        self.stand == Stand::Shut
    }

    /// It is no use any more unless it is named again.
    pub(super) fn is_vain(&self) -> bool {
        self.stand == Stand::Vain
    }

    /// Asks the gateway for a place, or for more time at the one that is there.
    /// The answer comes as [`Word::Entered`] with this `turn`.
    pub(super) fn enter(&mut self, turn: u64) {
        let (door, to) = (self.door.clone(), self.to.clone());
        let number = self.seat.as_ref().map(|seat| seat.number);
        let asked = std::thread::Builder::new()
            .name("call door".into())
            .spawn(move || {
                let seat = (door.enter)(number);
                let _ = to.send(Word::Entered {
                    turn,
                    gateway: door.gateway,
                    seat,
                });
            });
        self.stand = match asked {
            Ok(_) => Stand::Asked,
            Err(_) => Stand::Vain,
        };
    }

    /// What the gateway answered.
    pub(super) fn entered(&mut self, now: Instant, seat: Option<Seat>) {
        let before = self.seat.as_ref().map(|seat| seat.number);
        self.stand = match (&seat, before) {
            // The place that is there holds a little longer without it.
            (None, None) => Stand::Vain,
            _ => Stand::Open,
        };
        let Some(seat) = seat.filter(|seat| before != Some(seat.number)) else {
            return;
        };
        self.seat = Some(seat);
        self.joined = false;
        self.anew(now);
    }

    /// Whether frames come from there.
    pub(super) fn is(&self, from: SocketAddr) -> bool {
        let udp = self.seat.iter().flat_map(|seat| &seat.udp);
        from == self.own || udp.into_iter().any(|at| *at == from)
    }

    /// How the outside sees one of the own sockets, if it stands behind a
    /// router.
    pub(super) fn outside(&self) -> Option<(SocketAddr, SocketAddr)> {
        self.outside.filter(|(own, outside)| own != outside)
    }

    /// How long this way is waited for.
    fn patience(&self) -> Duration {
        if self.joined {
            PATIENT
        } else {
            PATIENT.min(BRIEF * (self.tried / WAYS + 1))
        }
    }

    /// The hellos that are due, from one of these sockets.
    pub(super) fn tick(
        &mut self,
        now: Instant,
        sockets: &[SocketAddr],
        send: impl FnOnce(SocketAddr, SocketAddr, &[u8]),
    ) {
        if now < self.asks || self.seat.is_none() {
            return;
        }
        let gone = match &self.via {
            None => true,
            Some(Via::Datagrams(own, _)) => !sockets.contains(own),
            Some(Via::Tunnel(_)) => false,
        };
        let patience = self.patience();
        let silent = self.since.is_some_and(|since| now - since > patience);
        if silent {
            self.tried += 1;
            if self.tried.is_multiple_of(WAYS) && self.stand == Stand::Open {
                self.stand = Stand::Vain;
            }
        }
        if gone || silent {
            self.via = self.way(sockets);
            self.since = None;
            if let Some(seat) = &mut self.seat {
                seat.side.moved();
            }
        }
        self.since.get_or_insert(now);
        self.asks = now + HELLO_RETRY;
        let Some(seat) = &mut self.seat else { return };
        let hello = seat.side.hello();
        match &self.via {
            Some(Via::Datagrams(own, to)) => send(*own, *to, &hello),
            Some(Via::Tunnel(tunnel)) => {
                let _ = tunnel.try_send(hello.to_vec());
            }
            None => {}
        }
    }

    /// The next way to try: the older internet, the newer one, a tunnel.
    fn way(&self, sockets: &[SocketAddr]) -> Option<Via> {
        let udp = self.seat.as_ref().map_or(&[][..], |seat| &seat.udp);
        (self.tried..self.tried + WAYS).find_map(|way| match way % WAYS {
            2 => self.tunnel(),
            kind => sockets.iter().find_map(|own| {
                let fits = |to: &&SocketAddr| to.is_ipv6() == own.is_ipv6();
                let to = udp.iter().find(fits)?;
                (own.is_ipv6() == (kind == 1)).then_some(Via::Datagrams(*own, *to))
            }),
        })
    }

    fn tunnel(&self) -> Option<Via> {
        let dig = self.door.dig.clone();
        let (give, take) = mpsc::sync_channel(QUEUE);
        let (to, waiting, own) = (self.to.clone(), self.waiting.clone(), self.own);
        std::thread::Builder::new()
            .name("call tunnel".into())
            .spawn(move || {
                crate::first::go();
                if let Ok(tunnel) = dig() {
                    run(tunnel, &take, own, &to, &waiting);
                }
            })
            .ok()?;
        Some(Via::Tunnel(give))
    }

    /// The network is another one: looks for the best way again.
    pub(super) fn anew(&mut self, now: Instant) {
        self.via = None;
        self.tried = 0;
        self.since = None;
        (self.asks, self.quiet) = (now, now);
    }

    /// The line looks for a way, so that it should not wait for this one.
    pub(super) fn hurry(&mut self, now: Instant) {
        self.asks = self.asks.min(now + HELLO_RETRY).max(self.quiet);
    }

    /// When the next hello is due.
    pub(super) fn asks(&self) -> Option<Instant> {
        self.seat.as_ref().map(|_| self.asks)
    }

    /// Passes a datagram on.
    pub(super) fn send(&self, bytes: &[u8], send: impl FnOnce(SocketAddr, SocketAddr, &[u8])) {
        let mut room = [0; MAX_FRAME];
        let Some(frame) = self
            .seat
            .as_ref()
            .and_then(|seat| seat.side.wrap(bytes, &mut room))
        else {
            return;
        };
        match &self.via {
            Some(Via::Datagrams(own, to)) => send(*own, *to, frame),
            Some(Via::Tunnel(tunnel)) => {
                let _ = tunnel.try_send(frame.to_vec());
            }
            None => {}
        }
    }

    /// A frame came over one of the sockets, or through the tunnel.
    pub(super) fn read(&mut self, now: Instant, socket: SocketAddr, frame: &[u8]) -> Brought {
        let Some(seat) = &mut self.seat else {
            return Brought::Nothing;
        };
        let outside = match seat.side.read(frame) {
            None => return Brought::Nothing,
            Some(Heard::Packet(datagram)) => {
                return Brought::Packet(frame.len() - datagram.len());
            }
            // What it says of the outside may be meant for such a copy.
            Some(Heard::Again { wait }) => {
                (self.asks, self.quiet) = (now + wait, now + wait);
                self.since = None;
                None
            }
            Some(Heard::Joined { outside }) => {
                (self.asks, self.quiet) = (now + HELLO_EVERY, now);
                self.since = None;
                self.joined = true;
                if self.stand == Stand::Vain {
                    self.stand = Stand::Open;
                }
                outside
            }
        };
        if let Some(outside) = outside {
            self.outside = Some((socket, outside));
        }
        if self.joined {
            Brought::Joined
        } else {
            Brought::Nothing
        }
    }

    /// Whether the way was there once.
    pub(super) fn joined(&self) -> bool {
        self.joined
    }
}

/// Carries frames both ways until either end is closed.
fn run(
    mut tunnel: Box<dyn Tunnel>,
    take: &Receiver<Vec<u8>>,
    own: SocketAddr,
    to: &Sender<Word>,
    waiting: &Arc<AtomicUsize>,
) {
    loop {
        match take.recv_timeout(TURNS) {
            Ok(frame) => tunnel.send(&frame),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        for _ in 0..TURN {
            let bytes = match tunnel.heard() {
                Ok(Some(bytes)) => bytes,
                Ok(None) => break,
                Err(Closed) => return,
            };
            if bytes.len() > MAX_FRAME || !wait(waiting) {
                continue;
            }
            let came = Came {
                at: Instant::now(),
                from: own,
                to: own,
                bytes,
                waiting: waiting.clone(),
            };
            if to.send(Word::Came(came)).is_err() {
                return;
            }
        }
    }
}

/// Whether this is one of the addresses nobody has.
pub(super) fn is_a_name(address: SocketAddr) -> bool {
    matches!(address.ip(), IpAddr::V6(ip) if ip.segments()[..2] == [0x2001, 0xdb8])
}

#[cfg(test)]
mod tests;
