//! A wire between the client under test and a local server that a test can
//! cut, let go quiet and mend, for what a train tunnel does to a game.
use anyhow::Result;
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
    thread,
    time::Duration,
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

/// A loopback port that leads to another loopback port while it is whole.
pub struct Wire {
    port: u16,
    condition: Arc<AtomicU8>,
}

impl Wire {
    /// Opens a free port that leads to `server` on this machine.
    pub fn to(server: u16) -> Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let port = listener.local_addr()?.port();
        let condition = Arc::new(AtomicU8::new(Condition::Whole as u8));
        let now = condition.clone();
        // Ends with the test's process: the listener has no other owner.
        thread::spawn(move || {
            for client in listener.incoming().flatten() {
                let now = now.clone();
                thread::spawn(move || carry(client, server, &now));
            }
        });
        Ok(Self { port, condition })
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
}

fn is(now: &AtomicU8, condition: Condition) -> bool {
    now.load(Ordering::SeqCst) == condition as u8
}

fn carry(client: TcpStream, server: u16, now: &Arc<AtomicU8>) {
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
    let answers = thread::spawn(move || pass(server_in, client, &back));
    pass(client_in, server, now);
    let _ = answers.join();
}

/// One direction, until either end closes or the wire is cut.
fn pass(mut from: TcpStream, mut to: TcpStream, now: &AtomicU8) {
    let tick = Duration::from_millis(50);
    let _ = from.set_read_timeout(Some(tick));
    let mut held = [0_u8; 16 * 1024];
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
}
