//! A guest's side of a LAN party: everything between an address and an open
//! connection, and nothing about what is shown.
//!
//! Whoever answers at an address may be anybody. So until the code is proven
//! this reads fixed messages of at most 512 bytes and nothing else, and after
//! it only the host that proved it. Every call ends by itself.
//!
//! The steps, and what a player sees of them, are in
//! `docs/play/lan-party.md`.

#![forbid(unsafe_code)]

use baylee_party_trust::knock::{Door, Knock};
use baylee_party_trust::{HostId, JoinCode, tls};
use baylee_party_wire::Versions;
use baylee_party_wire::door::{self, FromGuest, FromHost, Hello, Pass, Standing, Turned};
use baylee_party_wire::limits::{ASK_BYTES, PORT, STRANGER_TIME, TABLE_FRAME_BYTES, TELL_BYTES};
use baylee_party_wire::opening::{Opening, Place, Reply};
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;
use uuid::Uuid;

/// How long an address on one's own network has to answer.
const REACHED: Duration = Duration::from_secs(4);

/// An open connection to a room or a seat.
pub type Connection = WebSocketStream<TlsStream<TcpStream>>;

/// Why there is no connection.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Outside {
    /// Nobody answers there.
    #[error("nobody answers at this address")]
    Unreachable,
    /// Somebody answers who is no party, or the party stopped in the middle.
    #[error("no party answers at this address")]
    NoParty,
    /// The host has another build.
    #[error("the host has another version")]
    Version(Versions),
    /// The party takes nobody now.
    #[error("the party takes nobody now")]
    Closed(Standing),
    /// The code is wrong, or this is not the host that shows it.
    #[error("the code does not fit")]
    Code,
    /// The host turned them away at the end.
    #[error("the host turned them away")]
    Turned(Turned),
    /// The pass is void: removed, or the host started over.
    #[error("the pass is not known any more")]
    Unknown,
    /// There is no seat of theirs that is being played at this table.
    #[error("no seat at this table")]
    NoSeat,
}

impl From<io::Error> for Outside {
    fn from(_: io::Error) -> Self {
        Self::NoParty
    }
}

/// What a guest keeps of a party, in memory only.
#[derive(Clone, Debug)]
pub struct Inside {
    /// The party.
    pub party: Uuid,
    /// The host that proved the code, and the only one to come back to.
    pub host: HostId,
    /// The guest's own number.
    pub person: u32,
    /// What lets them back in.
    pub pass: Pass,
}

/// The address somebody typed off the host's screen, with or without the port.
/// Only numbers: a name would be asked of a server on the internet.
#[must_use]
pub fn typed(address: &str) -> Option<SocketAddr> {
    let address = address.trim();
    address.parse().ok().or_else(|| {
        let address: IpAddr = address.trim_matches(['[', ']']).parse().ok()?;
        Some(SocketAddr::new(address, PORT))
    })
}

/// Asks who is there, for a list or an address somebody typed. Nothing in the
/// answer is proven.
///
/// # Errors
/// [`Outside::Unreachable`] or [`Outside::NoParty`].
pub async fn look(address: SocketAddr) -> Result<Hello, Outside> {
    within(STRANGER_TIME, async {
        let mut stream = connect(address, Way::Door).await?;
        let hello = greeted(&mut stream).await?;
        let _ = stream.shutdown().await;
        Ok(hello)
    })
    .await
}

/// Proves the code both ways and gets a pass.
///
/// Slow on purpose: about a second of one core, on a blocking thread.
///
/// # Errors
/// [`Outside`]. After [`Outside::Code`] the host has been told nothing, and the
/// player types again.
pub async fn prove(
    address: SocketAddr,
    code: JoinCode,
    name: &str,
    ours: &Versions,
) -> Result<Inside, Outside> {
    within(STRANGER_TIME, async {
        let mut stream = connect(address, Way::Door).await?;
        let host = tls::presented(stream.get_ref().1).map_err(|_| Outside::NoParty)?;
        let hello = greeted(&mut stream).await?;
        if !hello.versions.same(ours) {
            return Err(Outside::Version(hello.versions));
        }
        if hello.standing != Standing::Open {
            return Err(Outside::Closed(hello.standing));
        }
        let (party, round) = (hello.party, hello.round);
        let (knock, first) =
            Knock::start(&code, host, Door { party, round }).map_err(|_| Outside::NoParty)?;
        say(&mut stream, &FromGuest::Knock(first)).await?;
        let answer = match hear(&mut stream).await? {
            FromHost::Answer(answer) => answer,
            FromHost::Turned(why) => return Err(Outside::Turned(why)),
            _ => return Err(Outside::NoParty),
        };
        let proof = tokio::task::spawn_blocking(move || knock.finish(&answer))
            .await
            .map_err(|_| Outside::NoParty)?
            .map_err(|_| Outside::Code)?;
        let name = name.to_owned();
        say(&mut stream, &FromGuest::Proof { proof, name }).await?;
        let last = hear(&mut stream).await?;
        let _ = stream.shutdown().await;
        match last {
            FromHost::Admitted { person, pass } => Ok(Inside {
                party,
                host,
                person,
                pass,
            }),
            FromHost::Turned(why) => Err(Outside::Turned(why)),
            _ => Err(Outside::NoParty),
        }
    })
    .await
}

/// Comes in with the pass: to the room, or to one's seat at a table.
///
/// # Errors
/// [`Outside`]. Another host at the same address is [`Outside::NoParty`]: the
/// pass is not shown to it.
pub async fn enter(
    address: SocketAddr,
    inside: &Inside,
    place: Place,
) -> Result<Connection, Outside> {
    within(STRANGER_TIME, async {
        let mut stream = connect(address, Way::Party(inside.host)).await?;
        let opening = Opening {
            pass: inside.pass.clone(),
            place,
        };
        stream.write_all(&opening.write()).await?;
        stream.flush().await?;
        match Reply::read(stream.read_u8().await?).map_err(|_| Outside::NoParty)? {
            Reply::Come => {}
            Reply::Unknown => return Err(Outside::Unknown),
            Reply::NoSeat => return Err(Outside::NoSeat),
        }
        let most = match place {
            Place::Room => TELL_BYTES,
            Place::Seat(_) => TABLE_FRAME_BYTES,
        };
        let config = WebSocketConfig::default()
            .max_message_size(Some(most))
            .max_frame_size(Some(most))
            // What cannot be sent within two requests is not worth keeping.
            .max_write_buffer_size(2 * ASK_BYTES + 128 * 1024);
        tokio_tungstenite::client_async_with_config("ws://party.invalid/", stream, Some(config))
            .await
            .map(|(socket, _)| socket)
            .map_err(|_| Outside::NoParty)
    })
    .await
}

enum Way {
    Door,
    Party(HostId),
}

async fn within<T>(
    time: Duration,
    steps: impl Future<Output = Result<T, Outside>>,
) -> Result<T, Outside> {
    timeout(time, steps).await.unwrap_or(Err(Outside::NoParty))
}

async fn connect(address: SocketAddr, way: Way) -> Result<TlsStream<TcpStream>, Outside> {
    let stream = timeout(REACHED, TcpStream::connect(address))
        .await
        .ok()
        .and_then(Result::ok)
        .ok_or(Outside::Unreachable)?;
    let _ = stream.set_nodelay(true);
    let config = match way {
        Way::Door => tls::to_the_door(),
        Way::Party(host) => tls::to_the_party(host),
    };
    Ok(TlsConnector::from(config)
        .connect(tls::server_name(), stream)
        .await?)
}

async fn greeted(stream: &mut TlsStream<TcpStream>) -> Result<Hello, Outside> {
    match hear(stream).await? {
        FromHost::Hello(hello) => Ok(hello),
        _ => Err(Outside::NoParty),
    }
}

async fn say(stream: &mut TlsStream<TcpStream>, message: &FromGuest) -> Result<(), Outside> {
    stream.write_all(&message.write()).await?;
    Ok(stream.flush().await?)
}

async fn hear(stream: &mut TlsStream<TcpStream>) -> Result<FromHost, Outside> {
    let mut head = [0; door::HEAD];
    stream.read_exact(&mut head).await?;
    let length = door::length(head).map_err(|_| Outside::NoParty)?;
    let mut body = vec![0; length];
    stream.read_exact(&mut body).await?;
    FromHost::read(head[0], &body).map_err(|_| Outside::NoParty)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_typed_with_or_without_its_port_and_a_name_is_none() {
        for (text, address) in [
            ("192.168.0.20", "192.168.0.20:28799"),
            (" 192.168.0.20:4000 ", "192.168.0.20:4000"),
            ("fd00::5", "[fd00::5]:28799"),
            ("[fd00::5]", "[fd00::5]:28799"),
            ("[fd00::5]:4000", "[fd00::5]:4000"),
        ] {
            assert_eq!(typed(text).unwrap().to_string(), address);
        }
        for text in [
            "",
            "example.org",
            "192.168.0",
            "192.168.0.20:99999",
            "http://1.2.3.4",
        ] {
            assert_eq!(typed(text), None, "{text}");
        }
    }
}
