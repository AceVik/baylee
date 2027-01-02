//! The way through the server, for two that do not reach each other, and for
//! whoever does not want to be seen.
//!
//! The line knows it as one more pair of addresses. They are taken from a
//! range where nobody lives (RFC 5737), one for each end, and never leave
//! this machine: what is meant for the other's is packed into the relay's
//! frames, and what the relay brings seems to come from there.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender};
use std::time::{Duration, Instant};

use central_api::call::relay::{HELLO_EVERY, HELLO_RETRY, Heard, MAX_FRAME, Place, Side};

use super::{Came, wait};
use crate::desk::Word;

/// How long a way to the relay may stay silent before the next one is tried.
const PATIENT: Duration = Duration::from_secs(3);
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

/// Opens the tunnel at this path of the relay. It may take its time.
pub type Dig = Arc<dyn Fn(&str) -> Result<Box<dyn Tunnel>, Closed> + Send + Sync>;

/// How frames get to the relay.
enum Via {
    /// From this socket to that address.
    Datagrams(SocketAddr, SocketAddr),
    Tunnel(SyncSender<Vec<u8>>),
}

pub(super) struct Relay {
    side: Side,
    place: Place,
    dig: Option<Dig>,
    /// This end and the other, as the line knows them.
    pub own: SocketAddr,
    pub other: SocketAddr,
    via: Option<Via>,
    /// How many ways were tried in vain since the last that worked.
    tried: usize,
    /// When to say hello again.
    asks: Instant,
    /// Since when no hello was answered.
    since: Option<Instant>,
    joined: bool,
    /// And it is the one over which the last hello went.
    settled: bool,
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

impl Relay {
    pub(super) fn new(
        place: Place,
        dig: Option<Dig>,
        first: bool,
        now: Instant,
        (to, waiting): (Sender<Word>, Arc<AtomicUsize>),
    ) -> Self {
        let end = |last| SocketAddr::from((Ipv4Addr::new(198, 51, 100, last), 40_000));
        let (own, other) = if first {
            (end(1), end(2))
        } else {
            (end(2), end(1))
        };
        Self {
            side: Side::new(&place),
            place,
            dig,
            own,
            other,
            via: None,
            tried: 0,
            asks: now,
            since: None,
            joined: false,
            settled: false,
            outside: None,
            to,
            waiting,
        }
    }

    /// Whether frames come from there.
    pub(super) fn is(&self, from: SocketAddr) -> bool {
        self.place.udp.contains(&from) || from == self.own
    }

    /// How the outside sees one of the own sockets, if it stands behind a
    /// router.
    pub(super) fn outside(&self) -> Option<(SocketAddr, SocketAddr)> {
        self.outside.filter(|(own, outside)| own != outside)
    }

    /// The hellos that are due, from one of these sockets. Gives `false`
    /// when every way was tried in vain.
    pub(super) fn tick(
        &mut self,
        now: Instant,
        sockets: &[SocketAddr],
        send: impl FnOnce(SocketAddr, SocketAddr, &[u8]),
    ) -> bool {
        if now < self.asks {
            return true;
        }
        let gone = match &self.via {
            None => true,
            Some(Via::Datagrams(own, _)) => !sockets.contains(own),
            Some(Via::Tunnel(_)) => false,
        };
        let silent = self.since.is_some_and(|since| now - since > PATIENT);
        let mut all = true;
        if gone || silent {
            if silent {
                self.tried += 1;
                all = self.tried % 3 != 0;
            }
            self.via = self.way(sockets);
            self.since = None;
        }
        self.since.get_or_insert(now);
        self.asks = now + HELLO_RETRY;
        let hello = self.side.hello();
        match &self.via {
            Some(Via::Datagrams(own, to)) => send(*own, *to, &hello),
            Some(Via::Tunnel(tunnel)) => {
                let _ = tunnel.try_send(hello.to_vec());
            }
            None => {}
        }
        all
    }

    /// The next way to try: the older internet, the newer one, a tunnel.
    fn way(&self, sockets: &[SocketAddr]) -> Option<Via> {
        (self.tried..self.tried + 3).find_map(|way| match way % 3 {
            2 => self.tunnel(),
            kind => sockets.iter().find_map(|own| {
                let fits = |to: &&SocketAddr| to.is_ipv6() == own.is_ipv6();
                let to = self.place.udp.iter().find(fits)?;
                (own.is_ipv6() == (kind == 1)).then_some(Via::Datagrams(*own, *to))
            }),
        })
    }

    fn tunnel(&self) -> Option<Via> {
        let (dig, path) = (self.dig.clone()?, self.place.socket.clone());
        let (give, take) = mpsc::sync_channel(QUEUE);
        let (to, waiting, own) = (self.to.clone(), self.waiting.clone(), self.own);
        std::thread::Builder::new()
            .name("call tunnel".into())
            .spawn(move || {
                crate::first::go();
                if let Ok(tunnel) = dig(&path) {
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
        self.settled = false;
        self.asks = now;
    }

    /// The line looks for a way, so that it should not wait for this one.
    pub(super) fn hurry(&mut self, now: Instant) {
        self.asks = self.asks.min(self.again(now));
    }

    /// When to answer that the relay wants to hear from here once more.
    ///
    /// At once while there is no way yet. Once there is one, somebody on the
    /// way may have sent a copy of the last hello from elsewhere, and the next
    /// one would say that it belongs there. The answer to the hello itself
    /// comes before this, and then it does not.
    fn again(&self, now: Instant) -> Instant {
        if self.settled { now + HELLO_RETRY } else { now }
    }

    /// When the next hello is due.
    pub(super) fn asks(&self) -> Instant {
        self.asks
    }

    /// Passes a datagram on.
    pub(super) fn send(&self, bytes: &[u8], send: impl FnOnce(SocketAddr, SocketAddr, &[u8])) {
        let mut room = [0; MAX_FRAME];
        let Some(frame) = self.side.wrap(bytes, &mut room) else {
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
        let outside = match self.side.read(frame) {
            None => return Brought::Nothing,
            Some(Heard::Packet(datagram)) => {
                return Brought::Packet(frame.len() - datagram.len());
            }
            // What it says of the outside may be meant for such a copy.
            Some(Heard::Again { .. }) => {
                self.asks = self.asks.min(self.again(now));
                self.since = None;
                None
            }
            Some(Heard::Joined { outside }) => {
                self.asks = now + HELLO_EVERY;
                self.since = None;
                self.joined = true;
                self.settled = true;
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
    matches!(address.ip(), IpAddr::V4(ip) if ip.octets()[..3] == [198, 51, 100])
}

#[cfg(test)]
mod tests;
