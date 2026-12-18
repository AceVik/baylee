//! Shared outbound control socket for the realm and its zone workers.
//!
//! Never bind a public listener on the worker. Credentials go only in the
//! upgrade header. Errors deliberately omit URLs, headers, bodies and payloads.

#![deny(unsafe_code)]

use std::time::Duration;

use baylee_world_protocol::MAX_FRAME;
use futures_util::{SinkExt, StreamExt};
use serde::{Serialize, de::DeserializeOwned};
use tokio::time::{Instant, timeout, timeout_at};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async_with_config,
    tungstenite::{
        self, Message,
        client::IntoClientRequest,
        http::{HeaderValue, header::AUTHORIZATION},
        protocol::WebSocketConfig,
    },
};
use url::{Host, Url};

const CONNECT_LIMIT: Duration = Duration::from_secs(15);
const READ_LIMIT: Duration = Duration::from_secs(30);
const WRITE_LIMIT: Duration = Duration::from_secs(5);

/// A redacted failure class, suitable for diagnostics even with hostile peers.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    /// Origin, transport policy or service path failed preflight.
    #[error(
        "expected a TLS gateway origin (plain WS only on numeric loopback) and a world service path"
    )]
    Origin,
    /// Invalid or absent credential.
    #[error("expected a 32 to 512 byte ASCII bearer token without whitespace")]
    Credential,
    /// TCP, TLS or HTTP upgrade failed before receiving an HTTP status.
    #[error("gateway connection or TLS handshake failed")]
    Dial,
    /// Only the status, never the received headers or body.
    #[error("gateway refused admission (HTTP {0})")]
    Refused(u16),
    /// The connection attempt or socket write exceeded its time budget.
    #[error("gateway connect or write deadline expired")]
    Timeout,
    /// The socket received no traffic within the heartbeat window.
    #[error("gateway link went silent")]
    Silent,
    /// WebSocket was closed or the lower-level transport failed.
    #[error("gateway disconnected")]
    Lost,
    /// Unexpected text message, oversize frame or invalid CBOR.
    #[error("invalid or oversized world frame")]
    Frame,
}

/// A configured gateway and one private role. Never print the credentials.
pub struct Endpoint {
    url: Url,
    authorization: HeaderValue,
}

impl Endpoint {
    /// Construct a service URL, with no redirects or caller-supplied userinfo.
    ///
    /// # Errors
    /// Refuses insecure remote origins, unexpected paths and invalid tokens.
    pub fn new(origin: &str, path: &str, token: &str) -> Result<Self, Error> {
        let mut url = Url::parse(origin).map_err(|_| Error::Origin)?;
        let local = match url.host().ok_or(Error::Origin)? {
            Host::Ipv4(ip) => ip.is_loopback(),
            Host::Ipv6(ip) => ip.is_loopback(),
            Host::Domain(_) => false,
        };
        let scheme = match url.scheme() {
            "https" | "wss" => "wss",
            "http" | "ws" if local => "ws",
            _ => return Err(Error::Origin),
        };
        let (route, version) = path.split_once("?version=").ok_or(Error::Origin)?;
        if !matches!(route, "/world/realm" | "/world/worker")
            || version.parse::<u32>().is_err()
            || url.path() != "/"
            || url.query().is_some()
            || url.fragment().is_some()
            || !url.username().is_empty()
            || url.password().is_some()
            || origin.contains('@')
            || origin.contains(char::is_whitespace)
        {
            return Err(Error::Origin);
        }
        url.set_scheme(scheme).map_err(|()| Error::Origin)?;
        url.set_path(route);
        url.set_query(Some(&format!("version={version}")));
        if !(32..=512).contains(&token.len()) || !token.bytes().all(|byte| byte.is_ascii_graphic())
        {
            return Err(Error::Credential);
        }
        let mut authorization =
            HeaderValue::from_str(&format!("Bearer {token}")).map_err(|_| Error::Credential)?;
        authorization.set_sensitive(true);
        Ok(Self { url, authorization })
    }

    /// Open a new connection. Each upgrade uses a fresh WebSocket nonce.
    ///
    /// # Errors
    /// Returns the failure class without retaining untrusted response data.
    pub async fn connect(&self) -> Result<Link, Error> {
        let mut request = self
            .url
            .as_str()
            .into_client_request()
            .map_err(|_| Error::Origin)?;
        request
            .headers_mut()
            .insert(AUTHORIZATION, self.authorization.clone());
        let config = WebSocketConfig::default()
            .write_buffer_size(0)
            .max_write_buffer_size(MAX_FRAME + 1024)
            .max_frame_size(Some(MAX_FRAME))
            .max_message_size(Some(MAX_FRAME));
        let (socket, _) = timeout(
            CONNECT_LIMIT,
            connect_async_with_config(request, Some(config), true),
        )
        .await
        .map_err(|_| Error::Timeout)?
        .map_err(|error| match error {
            tungstenite::Error::Http(response) => Error::Refused(response.status().as_u16()),
            _ => Error::Dial,
        })?;
        Ok(Link {
            socket,
            read_by: Instant::now() + READ_LIMIT,
        })
    }
}

/// One bounded, authenticated socket. Drop the link on any error.
pub struct Link {
    socket: WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>,
    read_by: Instant,
}

impl Link {
    /// Receive one CBOR message. Safe to cancel in a tick loop. The idle
    /// deadline belongs to the link and survives a cancelled read.
    ///
    /// # Errors
    /// A disconnected, silent or malformed peer ends this connection.
    pub async fn recv<T: DeserializeOwned>(&mut self) -> Result<T, Error> {
        loop {
            let frame = timeout_at(self.read_by, self.socket.next())
                .await
                .map_err(|_| Error::Silent)?
                .ok_or(Error::Lost)?
                .map_err(|error| match error {
                    tungstenite::Error::Capacity(_) => Error::Frame,
                    _ => Error::Lost,
                })?;
            self.read_by = Instant::now() + READ_LIMIT;
            match frame {
                Message::Binary(bytes) => {
                    return baylee_world_protocol::wire::decode(&bytes).map_err(|_| Error::Frame);
                }
                // Tungstenite queues the automatic pong. It is flushed when
                // next read or written, even if a tick cancels this call.
                Message::Ping(_) | Message::Pong(_) => {}
                Message::Close(_) => return Err(Error::Lost),
                Message::Text(_) | Message::Frame(_) => return Err(Error::Frame),
            }
        }
    }

    /// Send a single CBOR message. This operation never queues a later retry.
    ///
    /// # Errors
    /// Oversized messages, serialization failures and stalled or lost links.
    pub async fn send<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        let bytes = baylee_world_protocol::wire::encode(value).map_err(|_| Error::Frame)?;
        if bytes.len() > MAX_FRAME {
            return Err(Error::Frame);
        }
        timeout(WRITE_LIMIT, self.socket.send(Message::Binary(bytes.into())))
            .await
            .map_err(|_| Error::Timeout)?
            .map_err(|_| Error::Lost)
    }
}

/// Wait for a process shutdown signal, including service manager termination.
///
/// # Errors
/// The platform could not install a signal handler.
pub async fn shutdown() -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut term = signal(SignalKind::terminate())?;
        tokio::select! {
            _ = term.recv() => Ok(()),
            result = tokio::signal::ctrl_c() => result,
        }
    }
    #[cfg(not(unix))]
    tokio::signal::ctrl_c().await
}
