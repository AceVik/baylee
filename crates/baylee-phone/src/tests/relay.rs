//! A relay as a gateway's, as small as one can be: it believes every hello
//! that is signed, and passes on what comes.

use std::collections::HashMap;
use std::net::{SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use central_api::SignedToken;
use central_api::call::relay::{Frame, Key, Side, answer, readdress};

use crate::{Closed, Door, Seat, Tunnel, net};

/// Where a side's frames go.
#[derive(Clone)]
enum Way {
    Datagrams(SocketAddr),
    Tunnel(Sender<Vec<u8>>),
}

pub(super) struct Made {
    gateway: String,
    socket: Arc<UdpSocket>,
    at: SocketAddr,
    ways: Arc<Mutex<HashMap<u64, Way>>>,
    /// It answers nobody any more.
    gone: Arc<AtomicBool>,
    /// Which of the two gets no place.
    refuses: [Arc<AtomicBool>; 2],
}

const NUMBERS: [u64; 2] = [11, 22];

fn ticket(own: usize) -> SignedToken {
    SignedToken::try_from(format!("a.b.{own}")).unwrap()
}

/// Takes a frame that came one way, and passes it on or answers it.
fn pass(socket: &UdpSocket, ways: &Mutex<HashMap<u64, Way>>, came: Way, frame: &[u8]) {
    let send = |way: &Way, frame: &[u8]| match way {
        Way::Datagrams(to) => {
            let _ = socket.send_to(frame, to);
        }
        Way::Tunnel(to) => {
            let _ = to.send(frame.to_vec());
        }
    };
    let mut ways = ways.lock().unwrap();
    match Frame::read(frame) {
        Some(Frame::Hello(number, hello)) => {
            let own = NUMBERS.iter().position(|one| *one == number).unwrap();
            let key = Key::new(&ticket(own));
            let said = hello.proven(&key).unwrap();
            let outside = match &came {
                Way::Datagrams(from) => Some(*from),
                Way::Tunnel(_) => None,
            };
            // The first hello from anywhere only shows that one reads there.
            let joined = outside.is_none() || said.echo == [7; 8];
            let back = answer(&key, number, said, (joined, outside), [7; 8]);
            send(&came, &back);
            if joined {
                ways.insert(number, came);
            }
        }
        Some(Frame::Packet(number)) => {
            let other = NUMBERS[usize::from(number == NUMBERS[0])];
            if let Some(way) = ways.get(&other) {
                let mut frame = frame.to_vec();
                readdress(&mut frame, other);
                send(way, &frame);
            }
        }
        None => panic!("no frame"),
    }
}

impl Made {
    /// With `datagrams` or, as in some networks, without.
    pub(super) fn new(gateway: &str, datagrams: bool) -> Self {
        let socket = Arc::new(UdpSocket::bind((net::addresses()[0], 0)).unwrap());
        let at = socket.local_addr().unwrap();
        let ways = Arc::<Mutex<HashMap<u64, Way>>>::default();
        let gone = Arc::<AtomicBool>::default();
        if datagrams {
            let (socket, ways, gone) = (socket.clone(), ways.clone(), gone.clone());
            let long = Some(Duration::from_secs(20));
            socket.set_read_timeout(long).unwrap();
            std::thread::spawn(move || {
                let mut room = [0; 2048];
                while let Ok((long, from)) = socket.recv_from(&mut room) {
                    if !gone.load(Ordering::Relaxed) {
                        pass(&socket, &ways, Way::Datagrams(from), &room[..long]);
                    }
                }
            });
        }
        Self {
            gateway: gateway.into(),
            socket,
            at,
            ways,
            gone,
            refuses: Default::default(),
        }
    }

    /// This one gets no place.
    pub(super) fn refuse(&self, own: usize) {
        self.refuses[own].store(true, Ordering::Relaxed);
    }

    /// From now on it is silent.
    pub(super) fn end(&self) {
        self.gone.store(true, Ordering::Relaxed);
    }

    /// Whether somebody is there.
    pub(super) fn is_used(&self) -> bool {
        !self.ways.lock().unwrap().is_empty()
    }

    /// The door of one of the two.
    pub(super) fn door(&self, own: usize) -> Door {
        let (socket, ways, at) = (self.socket.clone(), self.ways.clone(), self.at);
        let (gone, closed) = (self.gone.clone(), self.gone.clone());
        let refuses = self.refuses[own].clone();
        Door {
            gateway: self.gateway.clone(),
            enter: Arc::new(move |_| {
                let gives = [&gone, &refuses]
                    .iter()
                    .all(|no| !no.load(Ordering::Relaxed));
                gives.then(|| Seat {
                    number: NUMBERS[own],
                    side: Side::new(NUMBERS[own], &ticket(own)),
                    udp: vec![at],
                })
            }),
            dig: Arc::new(move || {
                if closed.load(Ordering::Relaxed) {
                    return Err(Closed);
                }
                let (to, from) = mpsc::channel();
                Ok(Box::new(Hole {
                    socket: socket.clone(),
                    ways: ways.clone(),
                    to,
                    from,
                }))
            }),
        }
    }
}

struct Hole {
    socket: Arc<UdpSocket>,
    ways: Arc<Mutex<HashMap<u64, Way>>>,
    to: Sender<Vec<u8>>,
    from: Receiver<Vec<u8>>,
}

impl Tunnel for Hole {
    fn send(&mut self, frame: &[u8]) {
        let way = Way::Tunnel(self.to.clone());
        pass(&self.socket, &self.ways, way, frame);
    }

    fn heard(&mut self) -> Result<Option<Vec<u8>>, Closed> {
        Ok(self.from.try_recv().ok())
    }
}
