//! Private per-table IPC with mutual proof of the OS-kept pairing secret.
use super::Call;
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use sha2::Sha256;
use std::io;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use uuid::Uuid;
use zeroize::Zeroizing;

const AUTH_LIMIT: usize = 1024;
// Includes a deck document, serialized as a JSON string inside the call.
const CALL_LIMIT: usize = 1024 * 1024;
const REPLY_LIMIT: usize = 4 * 1024 * 1024;
const KEYRING: &str = "Baylee Game Seat MCP";
const HANDSHAKE: Duration = Duration::from_secs(3);
const TOTAL: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Deserialize, Serialize)]
pub(super) struct Id {
    pub table: Uuid,
    pub seat: u8,
    pub generation: u64,
}

impl Id {
    fn parse(value: &str) -> Option<Self> {
        let (table, rest) = value.split_once('.')?;
        let (seat, generation) = rest.split_once('.')?;
        let table = Uuid::parse_str(table).ok()?;
        let seat = seat.parse().ok()?;
        let generation = generation.parse().ok()?;
        (table.get_version_num() == 7 && seat < 8 && generation != 0).then_some(Self {
            table,
            seat,
            generation,
        })
    }

    fn key(self) -> Result<baylee_keyring::Entry, &'static str> {
        baylee_keyring::Entry::new(KEYRING, &self.to_string())
            .map_err(|_| "The operating system credential store is unavailable.")
    }

    pub fn store(self, key: &str) -> Result<(), &'static str> {
        self.key()?
            .set_password(key)
            .map_err(|_| "Could not save the pairing in the credential store.")
    }

    pub fn remove(self) {
        if let Ok(entry) = self.key() {
            let _ = entry.delete_credential();
        }
    }
}

#[test]
fn pairing_address_round_trips_every_online_chair() {
    let table = Uuid::now_v7();
    for seat in 0..=8 {
        let id = Id {
            table,
            seat,
            generation: 1,
        };
        assert_eq!(Id::parse(&id.to_string()), (seat < 8).then_some(id));
    }
}

impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}.{}.{}",
            self.table.simple(),
            self.seat,
            self.generation
        )
    }
}

#[derive(Deserialize, Serialize)]
struct Hello {
    instance: Uuid,
    id: Id,
    nonce: [u8; 32],
}

#[derive(Deserialize, Serialize)]
struct Challenge {
    proof: [u8; 32],
    nonce: [u8; 32],
}

pub(super) type Key = Arc<Zeroizing<String>>;

pub(super) fn secret() -> Result<Key, &'static str> {
    use std::fmt::Write as _;
    let mut random = Zeroizing::new([0; 32]);
    getrandom::fill(random.as_mut()).map_err(|_| "Could not generate a pairing secret.")?;
    let mut encoded = Zeroizing::new(String::with_capacity(64));
    for byte in random.iter() {
        let _ = write!(encoded, "{byte:02x}");
    }
    Ok(Arc::new(encoded))
}

fn nonce() -> io::Result<[u8; 32]> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|_| io::Error::other("randomness unavailable"))?;
    Ok(bytes)
}

struct Transcript<'a> {
    hello: &'a Hello,
    nonce: &'a [u8; 32],
    key: &'a str,
}

impl Transcript<'_> {
    fn mac(&self, role: &[u8], body: &[u8]) -> io::Result<Hmac<Sha256>> {
        let mut mac =
            Hmac::<Sha256>::new_from_slice(self.key.as_bytes()).map_err(io::Error::other)?;
        mac.update(b"baylee/game-seat-mcp/v1/");
        mac.update(role);
        mac.update(self.hello.id.table.as_bytes());
        mac.update(&[self.hello.id.seat]);
        mac.update(&self.hello.id.generation.to_le_bytes());
        mac.update(self.hello.instance.as_bytes());
        mac.update(&self.hello.nonce);
        mac.update(self.nonce);
        mac.update(body);
        Ok(mac)
    }

    fn prove(&self, role: &[u8], body: &[u8]) -> io::Result<[u8; 32]> {
        Ok(self.mac(role, body)?.finalize().into_bytes().into())
    }

    fn verify(&self, role: &[u8], body: &[u8], proof: &[u8; 32]) -> io::Result<()> {
        self.mac(role, body)?
            .verify_slice(proof)
            .map_err(|_| io::Error::new(io::ErrorKind::PermissionDenied, "bad pairing proof"))
    }

    async fn receive<T: DeserializeOwned>(
        &self,
        source: &mut (impl AsyncRead + Unpin),
        role: &[u8],
        limit: usize,
    ) -> io::Result<T> {
        let mut proof = [0; 32];
        source.read_exact(&mut proof).await?;
        let body = read_body(source, limit).await?;
        self.verify(role, &body, &proof)?;
        serde_json::from_slice(&body).map_err(io::Error::other)
    }

    async fn send<T: Serialize>(
        &self,
        out: &mut (impl AsyncWrite + Unpin),
        role: &[u8],
        value: &T,
        limit: usize,
    ) -> io::Result<()> {
        let body = serde_json::to_vec(value).map_err(io::Error::other)?;
        if body.len() > limit {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "message too large",
            ));
        }
        out.write_all(&self.prove(role, &body)?).await?;
        write_body(out, &body, limit).await
    }
}

async fn read<T: DeserializeOwned>(
    source: &mut (impl AsyncRead + Unpin),
    limit: usize,
) -> io::Result<T> {
    serde_json::from_slice(&read_body(source, limit).await?).map_err(io::Error::other)
}

async fn read_body(source: &mut (impl AsyncRead + Unpin), limit: usize) -> io::Result<Vec<u8>> {
    let size = source.read_u32_le().await? as usize;
    if size > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "message too large",
        ));
    }
    let mut bytes = vec![0; size];
    source.read_exact(&mut bytes).await?;
    Ok(bytes)
}

async fn write<T: Serialize>(
    out: &mut (impl AsyncWrite + Unpin),
    value: &T,
    limit: usize,
) -> io::Result<()> {
    let bytes = serde_json::to_vec(value).map_err(io::Error::other)?;
    write_body(out, &bytes, limit).await
}

async fn write_body(
    out: &mut (impl AsyncWrite + Unpin),
    bytes: &[u8],
    limit: usize,
) -> io::Result<()> {
    if bytes.len() > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "message too large",
        ));
    }
    let size = u32::try_from(bytes.len()).map_err(io::Error::other)?;
    out.write_u32_le(size).await?;
    out.write_all(bytes).await?;
    out.flush().await
}

pub(super) struct Client {
    instance: Uuid,
    id: Id,
    key: Zeroizing<String>,
}

impl Client {
    #[cfg(test)]
    pub(super) fn for_test(id: Id, key: &str) -> Self {
        Self {
            id,
            instance: Uuid::now_v7(),
            key: Zeroizing::new(key.to_owned()),
        }
    }

    pub fn open(pairing: &str) -> Result<Self, String> {
        let id = Id::parse(pairing).ok_or("Invalid pairing ID.")?;
        let key = id
            .key()?
            .get_password()
            .map_err(|_| "Pair this agent at the offline table first.")?;
        Ok(Self {
            id,
            instance: Uuid::now_v7(),
            key: Zeroizing::new(key),
        })
    }

    pub async fn call(&self, call: &Call) -> Result<Value, &'static str> {
        tokio::time::timeout(TOTAL, self.exchange(call))
            .await
            .map_err(
                |_| "Seat connection timed out. Retry a submission with its original request ID.",
            )?
            .map_err(|_| "The seat connection closed or refused this pairing.")
    }

    async fn exchange(&self, call: &Call) -> io::Result<Value> {
        let mut connection = platform::connect(self.id.table).await?;
        let hello = Hello {
            id: self.id,
            instance: self.instance,
            nonce: nonce()?,
        };
        write(&mut connection, &hello, AUTH_LIMIT).await?;
        let reply: Challenge = read(&mut connection, AUTH_LIMIT).await?;
        let transcript = Transcript {
            hello: &hello,
            nonce: &reply.nonce,
            key: &self.key,
        };
        transcript.verify(b"server", &[], &reply.proof)?;
        transcript
            .send(&mut connection, b"call", call, CALL_LIMIT)
            .await?;
        transcript
            .receive(&mut connection, b"reply", REPLY_LIMIT)
            .await
    }
}

pub(super) async fn serve<I: AsyncRead + AsyncWrite + Unpin>(
    mut conn: I,
    hub: Arc<super::table::Hub>,
) -> io::Result<()> {
    let (hello, nonce, key, call) = tokio::time::timeout(HANDSHAKE, async {
        let hello: Hello = read(&mut conn, AUTH_LIMIT).await?;
        let key = hub
            .key(hello.id)
            .ok_or_else(|| io::Error::new(io::ErrorKind::PermissionDenied, "pairing expired"))?;
        let nonce = nonce()?;
        let transcript = Transcript {
            hello: &hello,
            nonce: &nonce,
            key: &key,
        };
        let challenge = Challenge {
            proof: transcript.prove(b"server", &[])?,
            nonce,
        };
        write(&mut conn, &challenge, AUTH_LIMIT).await?;
        let call: Call = transcript.receive(&mut conn, b"call", CALL_LIMIT).await?;
        Ok::<_, io::Error>((hello, nonce, key, call))
    })
    .await??;
    let mut crossed = [0];
    let response = tokio::select! {
        result = hub.call(hello.id, hello.instance, call) => result,
        _ = conn.read(&mut crossed) => return Ok(()),
    };
    let transcript = Transcript {
        hello: &hello,
        nonce: &nonce,
        key: &key,
    };
    tokio::time::timeout(
        HANDSHAKE,
        transcript.send(&mut conn, b"reply", &response, REPLY_LIMIT),
    )
    .await?
}

pub(super) use platform::Listener;

#[cfg(test)]
#[test]
fn proofs_bind_instance_request_and_response() {
    let mut hello = Hello {
        id: Id {
            table: Uuid::now_v7(),
            seat: 1,
            generation: 1,
        },
        instance: Uuid::now_v7(),
        nonce: [1; 32],
    };
    let key = secret().unwrap();
    let context = Transcript {
        hello: &hello,
        nonce: &[2; 32],
        key: &key,
    };
    let proof = context.prove(b"call", b"original").unwrap();
    assert!(context.verify(b"call", b"original", &proof).is_ok());
    assert!(context.verify(b"reply", b"original", &proof).is_err());
    assert!(context.verify(b"call", b"modified", &proof).is_err());
    hello.instance = Uuid::now_v7();
    let other = Transcript {
        hello: &hello,
        nonce: &[2; 32],
        key: &key,
    };
    assert!(other.verify(b"call", b"original", &proof).is_err());
}

#[cfg(unix)]
mod platform {
    use super::{Uuid, io};
    use std::os::unix::fs::DirBuilderExt;
    use std::path::PathBuf;
    use tokio::net::{UnixListener, UnixStream};

    fn directory(table: Uuid) -> PathBuf {
        std::env::temp_dir().join(format!("baylee-mcp-{}", table.simple()))
    }

    pub struct Listener {
        path: PathBuf,
        socket: UnixListener,
    }

    impl Listener {
        pub fn bind(table: Uuid) -> io::Result<Self> {
            let dir = directory(table);
            std::fs::DirBuilder::new().mode(0o700).create(&dir)?;
            let path = dir.join("seat.sock");
            match UnixListener::bind(&path) {
                Ok(socket) => Ok(Self { path, socket }),
                Err(error) => {
                    let _ = std::fs::remove_dir(dir);
                    Err(error)
                }
            }
        }

        pub async fn accept(&mut self) -> io::Result<UnixStream> {
            self.socket.accept().await.map(|(stream, _)| stream)
        }
    }

    impl Drop for Listener {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.path);
            if let Some(dir) = self.path.parent() {
                let _ = std::fs::remove_dir(dir);
            }
        }
    }

    pub async fn connect(table: Uuid) -> io::Result<UnixStream> {
        UnixStream::connect(directory(table).join("seat.sock")).await
    }
}

#[cfg(windows)]
mod platform {
    use super::{Duration, HANDSHAKE, Uuid, io};
    use tokio::net::windows::named_pipe::{
        ClientOptions, NamedPipeClient, NamedPipeServer, ServerOptions,
    };

    fn name(table: Uuid) -> String {
        format!(r"\\.\pipe\baylee-mcp-{}", table.simple())
    }

    pub struct Listener {
        name: String,
        waiting: NamedPipeServer,
    }

    impl Listener {
        pub fn bind(table: Uuid) -> io::Result<Self> {
            let name = name(table);
            let waiting = ServerOptions::new()
                .first_pipe_instance(true)
                .reject_remote_clients(true)
                .create(&name)?;
            Ok(Self { name, waiting })
        }

        pub async fn accept(&mut self) -> io::Result<NamedPipeServer> {
            self.waiting.connect().await?;
            match ServerOptions::new()
                .reject_remote_clients(true)
                .create(&self.name)
            {
                Ok(next) => Ok(std::mem::replace(&mut self.waiting, next)),
                Err(error) => {
                    let _ = self.waiting.disconnect();
                    Err(error)
                }
            }
        }
    }

    pub async fn connect(table: Uuid) -> io::Result<NamedPipeClient> {
        const PIPE_BUSY: i32 = 231;
        let name = name(table);
        let until = tokio::time::Instant::now() + HANDSHAKE;
        loop {
            match ClientOptions::new().open(&name) {
                Err(error)
                    if error.raw_os_error() == Some(PIPE_BUSY)
                        && tokio::time::Instant::now() < until =>
                {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
                result => return result,
            }
        }
    }
}
