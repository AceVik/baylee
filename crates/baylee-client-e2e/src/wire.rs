//! A wire between the client under test and a local server that a test can
//! cut, let go quiet and mend, for what a train tunnel does to a game, and a
//! narrow line that several of them share, for what a download does to one.
use anyhow::Result;
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicU8, AtomicU64, Ordering},
        mpsc::{self, Sender},
    },
    thread,
    time::{Duration, Instant},
};

/// What the wire does with a connection and with every byte on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Condition {
    /// Bytes go through.
    Whole,
    /// Every connection is closed and a new one is refused at once.
    Cut,
    /// Connections stay open and nothing arrives, as on a dead radio link.
    Quiet,
}

/// Bytes read at once.
const PIECE: usize = 16 * 1024;
/// Pieces one connection has on a [`Line`] at once: half a megabyte, about what
/// a sender keeps under way on a home's connection.
const UNDER_WAY: usize = 32;

/// The way to the client that several wires share, as a home has only one:
/// everything on it arrives in turn, so what one of them carries makes the
/// others wait.
#[derive(Clone)]
pub struct Line {
    /// Bytes a second; 0 is a line that takes no time.
    rate: Arc<AtomicU64>,
    turns: Arc<Mutex<Sender<Piece>>>,
}

/// Some bytes on a [`Line`] and where they come out.
struct Piece {
    bytes: Vec<u8>,
    sent: Instant,
    load: Arc<Load>,
    out: Sender<Vec<u8>>,
}

/// What a wire carried to the client.
#[derive(Default)]
struct Load {
    bytes: AtomicU64,
    /// The longest a piece was on the line, in milliseconds.
    longest: AtomicU64,
}

impl Line {
    /// A line for `rate` bytes a second.
    #[must_use]
    pub fn new(rate: u64) -> Self {
        let (turns, pieces) = mpsc::channel::<Piece>();
        let rate = Arc::new(AtomicU64::new(rate));
        let now = rate.clone();
        // Ends when the last clone of the line is gone.
        thread::spawn(move || {
            let mut free = Instant::now();
            for piece in pieces {
                let size = piece.bytes.len() as u64;
                let rate = now.load(Ordering::SeqCst);
                if let Some(nanos) = (size * 1_000_000_000).checked_div(rate) {
                    free = free.max(Instant::now()) + Duration::from_nanos(nanos);
                    thread::sleep(free.saturating_duration_since(Instant::now()));
                }
                let took = piece.sent.elapsed().as_millis() as u64;
                piece.load.bytes.fetch_add(size, Ordering::SeqCst);
                piece.load.longest.fetch_max(took, Ordering::SeqCst);
                let _ = piece.out.send(piece.bytes);
            }
        });
        Self {
            rate,
            turns: Arc::new(Mutex::new(turns)),
        }
    }

    /// Bytes a second from now on.
    pub fn set(&self, rate: u64) {
        self.rate.store(rate, Ordering::SeqCst);
    }

    fn send(&self, piece: Piece) {
        let turns = self.turns.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = turns.send(piece);
    }
}

/// A loopback port that leads to another loopback port while it is whole.
pub struct Wire {
    port: u16,
    condition: Arc<AtomicU8>,
    load: Arc<Load>,
}

impl Wire {
    /// Opens a free port that leads to `server` on this machine.
    pub fn to(server: u16) -> Result<Self> {
        Self::open(server, None)
    }

    /// The same, and what the server says comes over `line`.
    pub fn over(line: &Line, server: u16) -> Result<Self> {
        Self::open(server, Some(line.clone()))
    }

    fn open(server: u16, line: Option<Line>) -> Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let port = listener.local_addr()?.port();
        let condition = Arc::new(AtomicU8::new(Condition::Whole as u8));
        let load = Arc::<Load>::default();
        let (now, carried) = (condition.clone(), load.clone());
        // Ends with the test's process: the listener has no other owner.
        thread::spawn(move || {
            for client in listener.incoming().flatten() {
                let now = now.clone();
                let line = line.clone().map(|line| (line, carried.clone()));
                thread::spawn(move || carry(client, server, &now, line));
            }
        });
        Ok(Self {
            port,
            condition,
            load,
        })
    }

    /// Where a client connects to.
    #[must_use]
    pub fn origin(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// From now on, for the open connections and for new ones.
    pub fn set(&self, condition: Condition) {
        self.condition.store(condition as u8, Ordering::SeqCst);
    }

    /// Bytes its line has brought the client.
    #[must_use]
    pub fn carried(&self) -> u64 {
        self.load.bytes.load(Ordering::SeqCst)
    }

    /// The longest anything was on its line since the last call.
    #[must_use]
    pub fn waited(&self) -> Duration {
        Duration::from_millis(self.load.longest.swap(0, Ordering::SeqCst))
    }
}

fn is(now: &AtomicU8, condition: Condition) -> bool {
    now.load(Ordering::SeqCst) == condition as u8
}

fn carry(client: TcpStream, server: u16, now: &Arc<AtomicU8>, line: Option<(Line, Arc<Load>)>) {
    if is(now, Condition::Cut) {
        return;
    }
    let to = SocketAddr::from((Ipv4Addr::LOCALHOST, server));
    let Ok(server) = TcpStream::connect_timeout(&to, Duration::from_secs(5)) else {
        return;
    };
    let (Ok(client_in), Ok(server_in)) = (client.try_clone(), server.try_clone()) else {
        return;
    };
    let back = now.clone();
    let answers = thread::spawn(move || match line {
        Some((line, load)) => pass_over(&line, &load, &server_in, &client, &back),
        None => pass(server_in, client, &back),
    });
    pass(client_in, server, now);
    let _ = answers.join();
}

/// One direction, until either end closes or the wire is cut.
fn pass(mut from: TcpStream, mut to: TcpStream, now: &AtomicU8) {
    let tick = Duration::from_millis(50);
    let _ = from.set_read_timeout(Some(tick));
    let mut held = [0_u8; PIECE];
    loop {
        if is(now, Condition::Cut) {
            break;
        }
        if is(now, Condition::Quiet) {
            thread::sleep(tick);
            continue;
        }
        match from.read(&mut held) {
            Ok(0) => break,
            Ok(n) => {
                if to.write_all(&held[..n]).is_err() {
                    break;
                }
            }
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(_) => break,
        }
    }
    let _ = from.shutdown(Shutdown::Both);
    let _ = to.shutdown(Shutdown::Both);
}

/// [`pass`] over a line: a piece leaves when there is room for it under way,
/// and comes out when its turn has come and the client reads.
fn pass_over(line: &Line, load: &Arc<Load>, from: &TcpStream, to: &TcpStream, now: &AtomicU8) {
    let (Ok(mut reads), Ok(mut writes)) = (from.try_clone(), to.try_clone()) else {
        return;
    };
    let tick = Duration::from_millis(50);
    let _ = reads.set_read_timeout(Some(tick));
    let (out, arrived) = mpsc::channel::<Vec<u8>>();
    let (room, leave) = mpsc::channel();
    for _ in 0..UNDER_WAY {
        let _ = room.send(());
    }
    let writer = thread::spawn(move || {
        for bytes in arrived {
            if writes.write_all(&bytes).is_err() || room.send(()).is_err() {
                break;
            }
        }
    });
    let mut held = [0_u8; PIECE];
    // Whether a place under way is kept for the next piece.
    let mut place = false;
    while !is(now, Condition::Cut) && !writer.is_finished() {
        if is(now, Condition::Quiet) {
            thread::sleep(tick);
            continue;
        }
        if !place {
            place = leave.recv_timeout(tick).is_ok();
            continue;
        }
        match reads.read(&mut held) {
            Ok(0) => break,
            Ok(n) => {
                place = false;
                line.send(Piece {
                    bytes: held[..n].to_vec(),
                    sent: Instant::now(),
                    load: load.clone(),
                    out: out.clone(),
                });
            }
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(_) => break,
        }
    }
    let _ = from.shutdown(Shutdown::Both);
    if is(now, Condition::Cut) {
        let _ = to.shutdown(Shutdown::Both);
    }
    // What is still on the line arrives before the connection ends.
    drop(out);
    let _ = writer.join();
    let _ = to.shutdown(Shutdown::Both);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn echo() -> u16 {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                thread::spawn(move || {
                    let (mut from, mut to) = (stream.try_clone().unwrap(), stream);
                    std::io::copy(&mut from, &mut to)
                });
            }
        });
        port
    }

    fn say(stream: &mut TcpStream, word: [u8; 4]) -> std::io::Result<[u8; 4]> {
        let mut heard = [0; 4];
        stream.write_all(&word)?;
        stream.read_exact(&mut heard)?;
        Ok(heard)
    }

    #[test]
    fn a_wire_can_be_cut_go_quiet_and_be_mended() {
        let wire = Wire::to(echo()).unwrap();
        let connect = || {
            let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, wire.port)).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_millis(400)))
                .unwrap();
            stream
        };
        let mut open = connect();
        assert_eq!(say(&mut open, *b"ping").unwrap(), *b"ping");
        wire.set(Condition::Quiet);
        thread::sleep(Duration::from_millis(120));
        assert!(say(&mut open, *b"hush").is_err());
        wire.set(Condition::Whole);
        let mut heard = [0; 4];
        open.read_exact(&mut heard).unwrap();
        assert_eq!(heard, *b"hush", "what was said into the silence arrives");
        wire.set(Condition::Cut);
        thread::sleep(Duration::from_millis(200));
        assert!(say(&mut open, *b"gone").is_err());
        assert!(say(&mut connect(), *b"gone").is_err());
        wire.set(Condition::Whole);
        assert_eq!(say(&mut connect(), *b"back").unwrap(), *b"back");
    }

    /// What one wire carries, the other waits for, until the line is wide
    /// again.
    #[test]
    fn two_wires_share_a_narrow_line() {
        let line = Line::new(400_000);
        let server = echo();
        let (bulk, talk) = (Wire::over(&line, server), Wire::over(&line, server));
        let (bulk, talk) = (bulk.unwrap(), talk.unwrap());
        let connect = |wire: &Wire| TcpStream::connect((Ipv4Addr::LOCALHOST, wire.port)).unwrap();
        let mut spoken = connect(&talk);
        assert_eq!(say(&mut spoken, *b"ping").unwrap(), *b"ping");
        assert!(talk.waited() < Duration::from_millis(100));

        let sent = vec![7; 600_000];
        let mut loaded = connect(&bulk);
        let mut sends = loaded.try_clone().unwrap();
        let begun = Instant::now();
        let sender = thread::spawn(move || sends.write_all(&sent));
        thread::sleep(Duration::from_millis(300));
        assert_eq!(say(&mut spoken, *b"wait").unwrap(), *b"wait");
        assert!(talk.waited() > Duration::from_millis(300));
        line.set(0);
        let mut heard = vec![0; 600_000];
        loaded.read_exact(&mut heard).unwrap();
        sender.join().unwrap().unwrap();
        assert!(begun.elapsed() > Duration::from_millis(600));
        assert_eq!(bulk.carried(), 600_000);
        assert_eq!(say(&mut spoken, *b"wide").unwrap(), *b"wide");
        assert!(talk.waited() < Duration::from_millis(100));
    }
}
