//! A relay as Central's, as small as one can be: it believes every hello
//! that is signed, and passes on what comes.

use std::collections::HashMap;
use std::net::{SocketAddr, UdpSocket};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use central_api::Token;
use central_api::call::relay::{Frame, Key, Place, answer, readdress};
use uuid::Uuid;

use crate::{Closed, Order, Tunnel, net};

/// Where a side's frames go.
#[derive(Clone)]
enum Way {
    Datagrams(SocketAddr),
    Tunnel(Sender<Vec<u8>>),
}

pub(super) struct Made {
    socket: Arc<UdpSocket>,
    at: SocketAddr,
    ways: Arc<Mutex<HashMap<u64, Way>>>,
}

const NUMBERS: [u64; 2] = [11, 22];

fn secret(own: usize) -> Token {
    Token::from_hex(&if own == 0 { "1" } else { "2" }.repeat(64)).unwrap()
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
            let key = Key::new(&secret(own));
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
    pub(super) fn new(datagrams: bool) -> Self {
        let socket = Arc::new(UdpSocket::bind((net::addresses()[0], 0)).unwrap());
        let at = socket.local_addr().unwrap();
        let ways = Arc::<Mutex<HashMap<u64, Way>>>::default();
        if datagrams {
            let (socket, ways) = (socket.clone(), ways.clone());
            let long = Some(Duration::from_secs(20));
            socket.set_read_timeout(long).unwrap();
            std::thread::spawn(move || {
                let mut room = [0; 2048];
                while let Ok((long, from)) = socket.recv_from(&mut room) {
                    pass(&socket, &ways, Way::Datagrams(from), &room[..long]);
                }
            });
        }
        Self { socket, at, ways }
    }

    /// The place of one of the two.
    pub(super) fn way(&self, own: usize, call: Uuid) -> Order {
        let (socket, ways) = (self.socket.clone(), self.ways.clone());
        Order::Way {
            call,
            place: Place {
                udp: vec![self.at],
                socket: "/call".into(),
                number: NUMBERS[own],
                secret: secret(own),
                join_seconds: 30,
            },
            dig: Some(Arc::new(move |path| {
                assert_eq!(path, "/call");
                let (to, from) = mpsc::channel();
                Ok(Box::new(Hole {
                    socket: socket.clone(),
                    ways: ways.clone(),
                    to,
                    from,
                }))
            })),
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
