//! The lines of a part's own log on their way to the gateway, whose
//! administrators read them beside its own (`baylee-gateway`'s `logring.rs`): a
//! datagram a line, over a socket in the private directory both share.
//!
//! Nobody waits long for one. A gateway that is away, or does not keep up,
//! misses some; the supervisor's own output has them all.

use std::io;
use std::path::Path;

/// The socket's name in the run directory.
#[cfg(unix)]
const SOCKET: &str = "lines.sock";
/// The longest line that is sent, in bytes, with its part's name: no system
/// takes less in one piece.
#[cfg(unix)]
const LONGEST: usize = 2_000;

/// The supervisor's end.
#[derive(Debug)]
pub(crate) struct Lines {
    #[cfg(unix)]
    socket: Option<std::os::unix::net::UnixDatagram>,
    #[cfg(unix)]
    to: std::path::PathBuf,
}

#[cfg(unix)]
impl Lines {
    /// To the gateway that listens in `run`, whenever one does.
    pub(crate) fn to(run: &Path) -> Self {
        let socket = std::os::unix::net::UnixDatagram::unbound().and_then(|socket| {
            socket.set_nonblocking(true)?;
            Ok(socket)
        });
        Self {
            socket: socket.ok(),
            to: run.join(SOCKET),
        }
    }

    /// Sends `line` of `part`'s log; false where nobody took it at once.
    pub(crate) fn send(&self, part: &str, line: &str) -> bool {
        let told = told(part, line);
        let sent = |socket: &std::os::unix::net::UnixDatagram| {
            socket.send_to(told.as_bytes(), &self.to).is_ok()
        };
        self.socket.as_ref().is_some_and(sent)
    }
}

/// There is no such socket: the lines are in the supervisor's output alone.
#[cfg(not(unix))]
impl Lines {
    pub(crate) fn to(_: &Path) -> Self {
        Self {}
    }

    #[allow(clippy::unused_self)] // called as it is on unix
    pub(crate) fn send(&self, _: &str, _: &str) -> bool {
        true
    }
}

/// A line as it is sent, cut where it is too long.
#[cfg(unix)]
fn told(part: &str, line: &str) -> String {
    let mut told = format!("{part}\t{line}");
    told.truncate(told.floor_char_boundary(LONGEST));
    told
}

/// The gateway's end.
#[derive(Debug)]
pub struct Heard {
    #[cfg(unix)]
    socket: std::os::unix::net::UnixDatagram,
}

impl Heard {
    /// Listens in the run directory, in place of a gateway that did before.
    ///
    /// # Errors
    /// The socket cannot be made, or there is no such thing on this system.
    #[cfg(unix)]
    pub fn at(run: &Path) -> io::Result<Self> {
        let place = run.join(SOCKET);
        match std::fs::remove_file(&place) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
        let socket = std::os::unix::net::UnixDatagram::bind(place)?;
        Ok(Self { socket })
    }

    /// Nothing listens here.
    ///
    /// # Errors
    /// Always.
    #[cfg(not(unix))]
    pub fn at(_: &Path) -> io::Result<Self> {
        Err(io::ErrorKind::Unsupported.into())
    }

    /// Waits for the next line: the part whose log it is of, and the line.
    ///
    /// # Errors
    /// The socket's.
    #[cfg(unix)]
    pub fn next(&self) -> io::Result<(String, String)> {
        let mut told = [0; LONGEST];
        loop {
            let length = match self.socket.recv(&mut told) {
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                length => length?,
            };
            if let Some((part, line)) = String::from_utf8_lossy(&told[..length]).split_once('\t') {
                return Ok((part.to_owned(), line.to_owned()));
            }
        }
    }

    /// Nothing comes.
    ///
    /// # Errors
    /// Always.
    #[cfg(not(unix))]
    pub fn next(&self) -> io::Result<(String, String)> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn a_line_reaches_whoever_listens_now() {
        let run = tempfile::tempdir().unwrap();
        let lines = Lines::to(run.path());
        assert!(!lines.send("agent", "nobody is there yet"));
        let first = Heard::at(run.path()).unwrap();
        assert!(lines.send("agent", "one\ttwo"));
        assert_eq!(first.next().unwrap(), ("agent".into(), "one\ttwo".into()));
        // The next gateway, in the same directory.
        let second = Heard::at(run.path()).unwrap();
        drop(first);
        assert!(lines.send("agent", "three"));
        assert_eq!(second.next().unwrap(), ("agent".into(), "three".into()));
    }

    #[test]
    fn nobody_waits_for_a_gateway_that_does_not_listen() {
        let run = tempfile::tempdir().unwrap();
        let lines = Lines::to(run.path());
        let heard = Heard::at(run.path()).unwrap();
        let all_taken =
            (0..20_000).all(|number| lines.send("agent", &format!("{number} {}", "x".repeat(500))));
        assert!(!all_taken, "it is told that somebody does not keep up");
        let (_, line) = heard.next().unwrap();
        assert!(
            line.starts_with("0 "),
            "the first are kept, and none is torn"
        );
    }

    #[test]
    fn a_line_that_is_too_long_is_cut_between_two_characters() {
        let told = told("agent", &"ü".repeat(LONGEST));
        assert!(told.len() <= LONGEST && told.len() > LONGEST - 2);
        assert!(told.ends_with('ü'));
    }
}
