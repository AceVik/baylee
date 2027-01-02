//! Every large desktop listens on the session's message bus for programs that
//! want the screen left alone (`org.freedesktop.ScreenSaver`), for as long as
//! they stay connected. A screen that stays on keeps the machine awake too,
//! and nothing else does that on every desktop, so a voice asks for the same.
//!
//! The bus is spoken to directly: two calls are sent and no answer is needed.
//! A machine without such a desktop goes on as it is set up.

use std::{
    fmt::Write as _,
    io::{self, Read, Write},
    os::{
        linux::net::SocketAddrExt,
        unix::{
            ffi::OsStringExt,
            fs::MetadataExt,
            net::{SocketAddr, UnixStream},
        },
    },
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    time::Duration,
};

use super::Need;

/// How long the bus may take for a word.
const PATIENCE: Duration = Duration::from_secs(2);

/// The bus itself, and who keeps the screen.
const BUS: &str = "org.freedesktop.DBus";
const SCREEN: &str = "org.freedesktop.ScreenSaver";

/// Ends the connection when it is dropped.
pub(super) struct Hold(#[expect(dead_code, reason = "its end is its word")] Option<Sender<()>>);

impl Hold {
    pub(super) fn new(_: Need) -> Self {
        let (keeps, kept) = mpsc::channel();
        // A bus may be slow, and the game draws meanwhile.
        let asks = std::thread::Builder::new().name("call awake".into());
        let asks = asks.spawn(move || drop(ask(addresses(), &kept)));
        Self(asks.is_ok().then_some(keeps))
    }
}

/// Asks at the first address that answers, and stays there until the call is
/// over.
fn ask(addresses: Vec<SocketAddr>, kept: &Receiver<()>) -> io::Result<()> {
    let streams = addresses.iter().map(UnixStream::connect_addr);
    let Some(mut stream) = streams.flatten().next() else {
        return Ok(());
    };
    stream.set_read_timeout(Some(PATIENCE))?;
    stream.set_write_timeout(Some(PATIENCE))?;
    // The bus compares the user with the one the socket belongs to.
    let user = std::fs::metadata("/proc/self")?.uid().to_string();
    let mut hello = String::from("\0AUTH EXTERNAL ");
    for digit in user.bytes() {
        let _ = write!(hello, "{digit:02x}");
    }
    hello.push_str("\r\n");
    stream.write_all(hello.as_bytes())?;
    if !welcome(&mut stream)? {
        return Ok(());
    }
    stream.write_all(b"BEGIN\r\n")?;
    stream.write_all(&call(1, BUS, "/org/freedesktop/DBus", "Hello", &[]))?;
    let why = ["Baylee", "a call"];
    stream.write_all(&call(
        2,
        SCREEN,
        "/org/freedesktop/ScreenSaver",
        "Inhibit",
        &why,
    ))?;
    // The answers stay unread: they are few and small.
    let _ = kept.recv();
    Ok(())
}

/// Whether the bus takes this user.
fn welcome(stream: &mut impl Read) -> io::Result<bool> {
    let (mut line, mut byte) = (Vec::new(), [0]);
    while !line.ends_with(b"\r\n") && line.len() < 512 {
        stream.read_exact(&mut byte)?;
        line.push(byte[0]);
    }
    Ok(line.starts_with(b"OK"))
}

/// Where the session's bus can be.
fn addresses() -> Vec<SocketAddr> {
    let named = std::env::var_os("DBUS_SESSION_BUS_ADDRESS");
    let named = named.and_then(|named| named.into_string().ok());
    let usual = std::env::var_os("XDG_RUNTIME_DIR").map(|folder| PathBuf::from(folder).join("bus"));
    let usual = usual.and_then(|path| SocketAddr::from_pathname(path).ok());
    let named = named
        .iter()
        .flat_map(|named| named.split(';').filter_map(address));
    named.chain(usual).collect()
}

/// One address of the bus: `unix:path=…` or `unix:abstract=…`, with what
/// else there is to say behind commas.
fn address(text: &str) -> Option<SocketAddr> {
    let parts = text.strip_prefix("unix:")?;
    parts
        .split(',')
        .find_map(|part| match part.split_once('=')? {
            ("path", name) => {
                let path = std::ffi::OsString::from_vec(unescaped(name)?);
                SocketAddr::from_pathname(path).ok()
            }
            ("abstract", name) => SocketAddr::from_abstract_name(unescaped(name)?).ok(),
            _ => None,
        })
}

/// A value of an address, in which `%2f` stands for a byte.
fn unescaped(text: &str) -> Option<Vec<u8>> {
    let (mut bytes, mut out) = (text.bytes(), Vec::new());
    while let Some(byte) = bytes.next() {
        out.push(if byte == b'%' {
            let digits = [bytes.next()?, bytes.next()?].map(|digit| (digit as char).to_digit(16));
            u8::try_from(digits[0]? * 16 + digits[1]?).ok()?
        } else {
            byte
        });
    }
    Some(out)
}

/// A method call of the D-Bus protocol, whose interface is called as its owner
/// is, with words for its arguments.
fn call(serial: u32, owner: &str, path: &str, method: &str, words: &[&str]) -> Vec<u8> {
    let mut body = Vec::new();
    for word in words {
        put(&mut body, word);
    }
    let mut fields = Vec::new();
    for (code, kind, text) in [
        (1, b'o', path),
        (2, b's', owner),
        (3, b's', method),
        (6, b's', owner),
    ] {
        align(&mut fields, 8);
        fields.extend([code, 1, kind, 0]);
        put(&mut fields, text);
    }
    if !words.is_empty() {
        align(&mut fields, 8);
        fields.extend([8, 1, b'g', 0, words.len() as u8]);
        fields.extend(words.iter().map(|_| b's'));
        fields.push(0);
    }
    // Little-endian, a call, and no service is started for it, version 1.
    let mut message = vec![b'l', 1, 2, 1];
    for number in [body.len() as u32, serial, fields.len() as u32] {
        message.extend(number.to_le_bytes());
    }
    // It has sixteen bytes, so the fields stand where they were aligned for.
    message.extend(fields);
    align(&mut message, 8);
    message.extend(body);
    message
}

/// A word with its length before it and a zero after it.
fn put(out: &mut Vec<u8>, text: &str) {
    align(out, 4);
    out.extend((text.len() as u32).to_le_bytes());
    out.extend(text.bytes());
    out.push(0);
}

fn align(out: &mut Vec<u8>, to: usize) {
    out.resize(out.len().next_multiple_of(to), 0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    /// Another implementation of the protocol wrote these down.
    #[test]
    fn a_call_reads_as_the_protocol_says() {
        let hello = call(
            1,
            "org.freedesktop.DBus",
            "/org/freedesktop/DBus",
            "Hello",
            &[],
        );
        let expected: &[u8] = b"l\x01\x02\x01\0\0\0\0\x01\0\0\0\x6d\0\0\0\
            \x01\x01o\0\x15\0\0\0/org/freedesktop/DBus\0\0\0\
            \x02\x01s\0\x14\0\0\0org.freedesktop.DBus\0\0\0\0\
            \x03\x01s\0\x05\0\0\0Hello\0\0\0\
            \x06\x01s\0\x14\0\0\0org.freedesktop.DBus\0\0\0\0";
        assert_eq!(hello, expected);
        let words = call(2, "a.b", "/", "C", &["Baylee", "a call"]);
        let (body, end) = (
            u32::from_le_bytes(words[4..8].try_into().unwrap()),
            words.len(),
        );
        assert_eq!(body, 23);
        assert_eq!(
            &words[end - 23..],
            b"\x06\0\0\0Baylee\0\0\x06\0\0\0a call\0"
        );
        assert_eq!((end - 23) % 8, 0);
        let signature = b"\x08\x01g\0\x02ss\0";
        assert!(words.windows(8).any(|part| part == signature));
    }

    #[test]
    fn a_bus_is_found_as_its_address_says() {
        let path = |text| address(text)?.as_pathname().map(std::path::Path::to_owned);
        let guid = "unix:path=/run/user/1000/bus,guid=5a";
        assert_eq!(path(guid), Some("/run/user/1000/bus".into()));
        assert_eq!(path("unix:path=/tmp/a%2cb%20c"), Some("/tmp/a,b c".into()));
        let named = address("unix:abstract=/tmp/dbus-X").unwrap();
        assert_eq!(named.as_abstract_name(), Some(&b"/tmp/dbus-X"[..]));
        for bad in [
            "",
            "unix:",
            "tcp:host=a,port=1",
            "unix:path=%2",
            "unix:path=%zz",
        ] {
            assert!(address(bad).is_none(), "{bad}");
        }
    }

    /// The bus hears both calls, and the connection ends with the call.
    #[test]
    fn it_asks_and_stays_until_the_call_is_over() {
        let name = format!("baylee-awake-{}", std::process::id());
        let place = SocketAddr::from_abstract_name(name).unwrap();
        let bus = UnixListener::bind_addr(&place).unwrap();
        let (keeps, kept) = mpsc::channel();
        let asks = std::thread::spawn(move || ask(vec![place], &kept));
        let (mut stream, _) = bus.accept().unwrap();
        stream.set_read_timeout(Some(PATIENCE)).unwrap();
        let mut line = Vec::new();
        while !line.ends_with(b"\r\n") {
            let mut byte = [0];
            stream.read_exact(&mut byte).unwrap();
            line.push(byte[0]);
        }
        assert!(line.starts_with(b"\0AUTH EXTERNAL 3"));
        stream.write_all(b"OK 1234\r\n").unwrap();
        let why = ["Baylee", "a call"];
        let screen = "org.freedesktop.ScreenSaver";
        let asked = call(2, screen, "/org/freedesktop/ScreenSaver", "Inhibit", &why);
        let mut heard = Vec::new();
        while !heard.ends_with(&asked) {
            let mut more = [0; 256];
            let read = stream.read(&mut more).unwrap();
            assert!(read > 0);
            heard.extend(&more[..read]);
        }
        assert!(heard.starts_with(b"BEGIN\r\nl\x01"));
        assert!(!asks.is_finished());
        drop(keeps);
        assert_eq!(stream.read(&mut [0; 16]).unwrap(), 0);
        asks.join().unwrap().unwrap();
    }

    #[test]
    fn a_bus_that_says_no_is_left_alone() {
        assert!(!welcome(&mut &b"REJECTED EXTERNAL\r\n"[..]).unwrap());
        assert!(!welcome(&mut &[b'a'; 600][..]).unwrap());
        assert!(welcome(&mut &b"OK 12\r\n"[..]).unwrap());
        assert!(welcome(&mut &b"OK"[..]).is_err());
    }
}
