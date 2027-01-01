//! The client's one door to the network: HTTP requests and websockets, with
//! the certificate policy in one place.
//!
//! # Which certificates are trusted
//!
//! Every build verifies certificates. A gateway at `https://` or `wss://`
//! must show a certificate that chains to a public root (`webpki-roots`), or
//! nothing is sent to it. Development uses the explicit numeric loopback
//! origins admitted by Central; it does not weaken TLS for real gateways.
//! Gateway HTTP requests never follow redirects, including requests carrying
//! credentials in their body rather than in Authorization headers.
//! Cleartext HTTP/WS is allowed only to numeric loopback addresses, never a
//! hostname that could resolve to an external machine.
//!
//! # Why not `ehttp` and `ewebsock` directly
//!
//! Both are what the browser build still uses — there the browser checks
//! certificates and nothing here can change that. Natively neither lets its
//! TLS be configured, so the native half is our own: a `ureq` agent for HTTP
//! and a tungstenite client for sockets, each handed the configuration below.
//! The types callers see stay `ehttp`'s and `ewebsock`'s, so a call site
//! changes one path and nothing else.

#[cfg(not(target_arch = "wasm32"))]
pub use native::{
    CARRIES_HEADERS, HEARS_PINGS, WsReceiver, WsSender, drain_socket, fetch, fetch_blocking,
    fetch_limited, in_a_second, tls, ws_connect, ws_connect_with_bearer,
    ws_connect_with_bearer_status,
};

#[cfg(target_arch = "wasm32")]
pub use ehttp::fetch;
#[cfg(target_arch = "wasm32")]
pub use ewebsock::WsReceiver;
#[cfg(target_arch = "wasm32")]
pub use page::{
    CARRIES_HEADERS, HEARS_PINGS, WsSender, drain_socket, fetch_limited, in_a_second, ws_connect,
    ws_connect_with_bearer,
};

#[cfg(target_arch = "wasm32")]
mod page;
#[cfg(not(target_arch = "wasm32"))]
mod native {
    use bevy::log::tracing::dispatcher::{self, Dispatch};
    use ewebsock::{WsEvent, WsMessage};
    use std::ops::ControlFlow;
    use std::sync::mpsc::TryRecvError;
    use std::sync::{Arc, LazyLock, OnceLock};
    use tungstenite::stream::MaybeTlsStream;

    mod handshake;
    mod limits;
    mod receiver;
    mod sender;
    pub use receiver::WsReceiver;
    pub use sender::WsSender;

    // Tungstenite traces complete handshakes and received frames, including
    // credentials. Bevy's LogTracer forwards the log facade to this thread's
    // dispatcher. Silence just the raw I/O even under RUST_LOG=trace, leaving
    // the caller's typed diagnostics and other threads alone.
    fn private_io() -> dispatcher::DefaultGuard {
        dispatcher::set_default(&Dispatch::none())
    }

    fn check_address(uri: &ureq::http::Uri, clear: &str, secure: &str) -> Result<(), String> {
        check_address_of(
            baylee_client_core::deployment::current(),
            uri,
            clear,
            secure,
        )
    }

    /// The last look before anything is sent: whatever list or link an address came
    /// from, a client of one deployment asks nothing of the other.
    fn check_address_of(
        here: baylee_client_core::deployment::Deployment,
        uri: &ureq::http::Uri,
        clear: &str,
        secure: &str,
    ) -> Result<(), String> {
        let host = uri.host().ok_or("the URL names no host")?;
        if baylee_client_core::deployment::is_foreign_to(here, &uri.to_string()) {
            return Err("the address belongs to another Baylee deployment".into());
        }
        if uri
            .authority()
            .is_some_and(|authority| authority.as_str().contains('@'))
        {
            return Err("credentials in transport URLs are not allowed".into());
        }
        let scheme = uri.scheme_str().ok_or("the URL names no scheme")?;
        if scheme == secure {
            return Ok(());
        }
        let loopback = host
            .trim_start_matches('[')
            .trim_end_matches(']')
            .parse::<std::net::IpAddr>()
            .is_ok_and(|address| address.is_loopback());
        if scheme == clear && loopback {
            Ok(())
        } else {
            Err("transport requires TLS or a numeric loopback address".into())
        }
    }

    // Catalog responses can be much larger than ordinary account traffic.
    // Routes with smaller protocols use fetch_limited instead.
    const MAX_RESPONSE_BYTES: usize = 256 * 1024 * 1024;
    /// The most of an answer that is not a success this reads: a deck's
    /// refusal names its cards, the rest are a sentence.
    const MAX_REFUSAL_BYTES: usize = 64 * 1024;
    const REQUEST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);
    const MAX_REQUEST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(120);
    const CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

    /// The certificate settings for a `ureq` agent: strict in every profile.
    ///
    /// `platform` asks for the system's own trust store, which
    /// is what card art uses (#250). Android's `NativeActivity` does not
    /// bundle the platform verifier's Java bridge. Selecting it panics on
    /// the first artwork request, so use the same public roots as the gateway.
    pub fn tls(platform: bool) -> ureq::tls::TlsConfig {
        use ureq::tls::{RootCerts, TlsConfig};
        let roots = if platform && !cfg!(target_os = "android") {
            RootCerts::PlatformVerifier
        } else {
            RootCerts::WebPki
        };
        TlsConfig::builder().root_certs(roots).build()
    }

    /// The agent every gateway request goes through.
    static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| {
        ureq::Agent::config_builder()
            .tls_config(tls(false))
            .http_status_as_error(false)
            .max_redirects(0)
            .timeout_connect(Some(CONNECT_TIMEOUT))
            .timeout_global(Some(REQUEST_TIMEOUT))
            .build()
            .new_agent()
    });

    /// `ehttp::fetch`, natively, under this module's certificate policy: the
    /// request runs on a thread of its own and the answer comes back through
    /// `on_done`, exactly as `ehttp` hands it.
    pub fn fetch(
        request: ehttp::Request,
        on_done: impl 'static + Send + FnOnce(ehttp::Result<ehttp::Response>),
    ) {
        fetch_limited(request, MAX_RESPONSE_BYTES, on_done);
    }

    /// Receive at most `limit` body bytes, including any HTTP-level inflation.
    /// The streaming reader stops at limit + 1 even without Content-Length.
    pub fn fetch_limited(
        request: ehttp::Request,
        limit: usize,
        on_done: impl 'static + Send + FnOnce(ehttp::Result<ehttp::Response>),
    ) {
        let spawned = std::thread::Builder::new()
            .name("baylee-http".to_owned())
            .spawn(move || on_done(fetch_blocking_limited(&request, limit)));
        if let Err(err) = spawned {
            bevy::log::error!(%err, "could not start an HTTP request");
        }
    }

    /// Whether a server's pings are told of (`WsEvent::Message`): they are.
    pub const HEARS_PINGS: bool = true;

    /// Whether a socket can be dialled with a header of ours.
    pub const CARRIES_HEADERS: bool = true;

    /// One bounded snapshot, so a continuously sending peer cannot keep a UI
    /// drain loop alive indefinitely.
    pub fn drain_socket(receiver: &WsReceiver) -> Vec<WsEvent> {
        receiver.drain()
    }

    /// Does `then` a second from now, on the thread that asked: that of a
    /// request, never the frames'. A server that is not ready yet is asked
    /// again.
    pub fn in_a_second(then: impl 'static + Send + FnOnce()) {
        std::thread::sleep(std::time::Duration::from_secs(1));
        then();
    }

    /// The same request, answered on the calling thread: for the one
    /// request that must go out before the process ends (a deletion whose
    /// Undo the player let run out by quitting, S-10).
    ///
    /// # Errors
    ///
    /// Errs, with the reason as text, when the request fails or the response is larger than the limit.
    pub fn fetch_blocking(request: &ehttp::Request) -> ehttp::Result<ehttp::Response> {
        fetch_blocking_limited(request, MAX_RESPONSE_BYTES)
    }

    fn fetch_blocking_limited(
        request: &ehttp::Request,
        limit: usize,
    ) -> ehttp::Result<ehttp::Response> {
        let _private = private_io();
        let mut builder = ureq::http::Request::builder()
            .method(request.method.as_str())
            .uri(&request.url);
        for (key, value) in &request.headers {
            builder = builder.header(key, value);
        }
        let asked = builder
            .body(request.body.clone())
            .map_err(|err| err.to_string())?;
        check_address(asked.uri(), "http", "https")?;
        let timeout = request
            .timeout
            .filter(|timeout| !timeout.is_zero())
            .unwrap_or(REQUEST_TIMEOUT)
            .min(MAX_REQUEST_TIMEOUT);
        let asked = AGENT
            .configure_request(asked)
            .timeout_global(Some(timeout))
            .timeout_recv_body(Some(timeout))
            .build();
        let mut answer = AGENT.run(asked).map_err(|err| err.to_string())?;

        let status = answer.status();
        let mut headers = ehttp::Headers::default();
        for (key, value) in answer.headers() {
            if let Ok(value) = value.to_str() {
                headers.insert(key, value);
            }
        }
        headers.sort();
        let bytes = if request.method == ehttp::Method::HEAD {
            Vec::new()
        } else if status.is_success() {
            limits::read_body(answer.body_mut().as_reader(), limit)?
        } else {
            // A refusal is a sentence: no reason to hold what any host says
            // is one, and a body past this reads as no answer.
            limits::read_body(answer.body_mut().as_reader(), limit.min(MAX_REFUSAL_BYTES))
                .unwrap_or_default()
        };
        Ok(ehttp::Response {
            url: request.url.clone(),
            ok: status.is_success(),
            status: status.as_u16(),
            status_text: status.canonical_reason().unwrap_or("ERROR").to_owned(),
            headers,
            bytes,
        })
    }

    /// `ewebsock::connect`, natively, under this module's certificate
    /// policy. Events arrive on the returned receiver as `ewebsock` delivers
    /// them: `Opened`, messages, then `Closed` or `Error`.
    ///
    /// # Errors
    ///
    /// Errs with the reason, as text, when the socket cannot be set up.
    pub fn ws_connect(
        url: impl Into<String>,
        options: ewebsock::Options,
    ) -> Result<(WsSender, WsReceiver), String> {
        ws_connect_inner(url.into(), None, options, None)
    }

    /// Opens a WebSocket with an `Authorization: Bearer ...` header so the
    /// session token never travels in a URL.
    ///
    /// # Errors
    ///
    /// Errs with the reason, as text, when the socket cannot be set up.
    pub fn ws_connect_with_bearer(
        url: impl Into<String>,
        bearer: zeroize::Zeroizing<String>,
        options: ewebsock::Options,
    ) -> Result<(WsSender, WsReceiver), String> {
        ws_connect_inner(url.into(), Some(bearer), options, None)
    }

    /// Like [`ws_connect_with_bearer`], but also records an HTTP rejection's
    /// numeric status before publishing the error event. Supply a fresh
    /// empty cell per dial. Response headers and bodies stay on the worker.
    ///
    /// # Errors
    ///
    /// Returns an error if the socket worker cannot be started.
    pub fn ws_connect_with_bearer_status(
        url: impl Into<String>,
        bearer: zeroize::Zeroizing<String>,
        options: ewebsock::Options,
        rejected: Arc<OnceLock<u16>>,
    ) -> Result<(WsSender, WsReceiver), String> {
        ws_connect_inner(url.into(), Some(bearer), options, Some(rejected))
    }

    fn ws_connect_inner(
        url: String,
        bearer: Option<zeroize::Zeroizing<String>>,
        options: ewebsock::Options,
        rejected: Option<Arc<OnceLock<u16>>>,
    ) -> Result<(WsSender, WsReceiver), String> {
        let (receiver, on_event) = WsReceiver::new();
        let (sender, rx) = sender::channel(Arc::clone(&on_event), receiver.cancellation());
        std::thread::Builder::new()
            .name("baylee-socket".to_owned())
            .spawn(move || {
                if let Err(err) = run_socket_with_bearer(
                    &url,
                    bearer.as_deref(),
                    &options,
                    &*on_event,
                    &rx,
                    rejected.as_deref(),
                ) {
                    let _ = on_event(WsEvent::Error(err));
                }
            })
            .map_err(|err| format!("Failed to spawn thread: {err}"))?;
        Ok((sender, receiver))
    }

    /// The rustls settings a `wss://` socket is opened with.
    fn socket_tls() -> Arc<rustls::ClientConfig> {
        static CONFIG: LazyLock<Arc<rustls::ClientConfig>> = LazyLock::new(|| {
            #[expect(
                deprecated,
                reason = "ring has no post-quantum key exchange; it stays until the owner decides on aws-lc-rs"
            )]
            let provider = Arc::new(rustls::crypto::ring::default_provider());
            let builder = rustls::ClientConfig::builder_with_provider(provider)
                .with_safe_default_protocol_versions()
                .expect("ring supports the default protocol versions");
            let roots = rustls::RootCertStore {
                roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
            };
            let config = builder.with_root_certificates(roots).with_no_client_auth();
            Arc::new(config)
        });
        CONFIG.clone()
    }

    // ewebsock 0.8's From<Options> targets tungstenite 0.24, not this version.
    fn socket_config(options: &ewebsock::Options) -> tungstenite::protocol::WebSocketConfig {
        let max_frame_size = (options.max_incoming_frame_size != usize::MAX)
            .then_some(options.max_incoming_frame_size);
        tungstenite::protocol::WebSocketConfig::default()
            // 0.24 read in 4 KiB chunks; the new 128 KiB default costs more per socket.
            .read_buffer_size(4 * 1024)
            .max_frame_size(max_frame_size)
    }

    #[cfg(test)]
    fn run_socket(
        url: &str,
        options: &ewebsock::Options,
        on_event: &(dyn Fn(WsEvent) -> ControlFlow<()> + Send),
        rx: &sender::SocketQueue,
    ) -> Result<(), String> {
        run_socket_with_bearer(url, None, options, on_event, rx, None)
    }

    fn run_socket_with_bearer(
        url: &str,
        bearer: Option<&String>,
        options: &ewebsock::Options,
        on_event: &(dyn Fn(WsEvent) -> ControlFlow<()> + Send),
        rx: &sender::SocketQueue,
        rejected: Option<&OnceLock<u16>>,
    ) -> Result<(), String> {
        run_socket_with_budget_and_bearer(
            url,
            bearer,
            options,
            on_event,
            rx,
            std::time::Duration::from_secs(15),
            rejected,
        )
    }

    /// What a close frame comes to. A gateway says why in it
    /// (`docs/protocol/connecting.md` §"Refusals"), and the events have no
    /// room for one.
    fn closed_event(frame: Option<tungstenite::protocol::CloseFrame>) -> WsEvent {
        let refusal = frame.and_then(|frame| {
            baylee_client_core::refusal::of_close(frame.code.into(), frame.reason.as_str())
        });
        refusal.map_or(WsEvent::Closed, |refusal| {
            WsEvent::Error(baylee_client_core::refusal::socket_error(&refusal))
        })
    }

    #[cfg(test)]
    fn run_socket_with_budget(
        url: &str,
        options: &ewebsock::Options,
        on_event: &(dyn Fn(WsEvent) -> ControlFlow<()> + Send),
        rx: &sender::SocketQueue,
        budget: std::time::Duration,
    ) -> Result<(), String> {
        run_socket_with_budget_and_bearer(url, None, options, on_event, rx, budget, None)
    }

    fn build_ws_request(
        url: &str,
        bearer: Option<&String>,
    ) -> Result<(tungstenite::http::Uri, tungstenite::http::Request<()>), String> {
        use tungstenite::client::IntoClientRequest as _;
        let uri: tungstenite::http::Uri = url
            .parse()
            .map_err(|err| format!("Failed to parse WebSocket URL: {err}"))?;
        check_address(&uri, "ws", "wss")?;
        let mut request = uri
            .clone()
            .into_client_request()
            .map_err(|err| format!("Failed to build WebSocket request: {err}"))?;
        if let Some(bearer) = bearer {
            let mut value = tungstenite::http::HeaderValue::from_str(bearer.as_str())
                .map_err(|_| "Invalid Authorization header".to_owned())?;
            value.set_sensitive(true);
            request
                .headers_mut()
                .insert(tungstenite::http::header::AUTHORIZATION, value);
        }
        Ok((uri, request))
    }

    fn open_socket(
        url: &str,
        bearer: Option<&String>,
        options: &ewebsock::Options,
        budget: std::time::Duration,
        rejected: Option<&OnceLock<u16>>,
    ) -> Result<tungstenite::WebSocket<MaybeTlsStream<handshake::Stream>>, String> {
        let (uri, request) = build_ws_request(url, bearer)?;
        let stream = handshake::Stream::connect(&uri, budget)?;
        let read_timeout = options.read_timeout;
        let config = socket_config(options);
        let (mut socket, _) = tungstenite::client_tls_with_config(
            request,
            stream,
            Some(config),
            Some(tungstenite::Connector::Rustls(socket_tls())),
        )
        .map_err(|err| {
            if let Some(status) = rejected {
                if let tungstenite::HandshakeError::Failure(tungstenite::Error::Http(reply)) = &err
                {
                    let _ = status.set(reply.status().as_u16());
                }
                "WebSocket upgrade failed".to_owned()
            } else {
                format!("Connect: {err}")
            }
        })?;

        // Without a read timeout the read below would hold the thread and no
        // queued message would ever go out.
        let timeout = read_timeout
            .filter(|t| !t.is_zero())
            .or(Some(std::time::Duration::from_millis(10)));
        match socket.get_mut() {
            MaybeTlsStream::Plain(s) => s.finish_handshake(timeout),
            MaybeTlsStream::Rustls(s) => s.get_mut().finish_handshake(timeout),
            _ => Ok(()),
        }
        .map_err(|err| format!("failed to set read timeout: {err}"))?;
        Ok(socket)
    }

    fn run_socket_with_budget_and_bearer(
        url: &str,
        bearer: Option<&String>,
        options: &ewebsock::Options,
        on_event: &(dyn Fn(WsEvent) -> ControlFlow<()> + Send),
        rx: &sender::SocketQueue,
        budget: std::time::Duration,
        rejected: Option<&OnceLock<u16>>,
    ) -> Result<(), String> {
        let _private = private_io();
        let mut socket = open_socket(url, bearer, options, budget, rejected)?;

        if on_event(WsEvent::Opened).is_break() {
            return socket.close(None).map_err(|err| err.to_string());
        }
        loop {
            let mut wrote = false;
            loop {
                match rx.try_recv() {
                    Ok(queued) => {
                        let sender::Queued {
                            message,
                            charge: _charge,
                        } = queued;
                        let message = match message {
                            WsMessage::Text(text) => tungstenite::Message::Text(text.into()),
                            WsMessage::Binary(data) => tungstenite::Message::Binary(data.into()),
                            WsMessage::Ping(data) => tungstenite::Message::Ping(data.into()),
                            WsMessage::Pong(data) => tungstenite::Message::Pong(data.into()),
                            WsMessage::Unknown(_) => continue,
                        };
                        if let Err(err) = socket.write(message) {
                            socket.close(None).ok();
                            return Err(format!("send: {err}"));
                        }
                        wrote = true;
                    }
                    Err(TryRecvError::Disconnected) => {
                        socket.close(None).ok();
                        socket.flush().ok();
                        return Ok(());
                    }
                    Err(TryRecvError::Empty) => break,
                }
            }
            if wrote && let Err(err) = socket.flush() {
                socket.close(None).ok();
                return Err(format!("flush: {err}"));
            }
            let control = match socket.read() {
                Ok(tungstenite::Message::Text(text)) => {
                    on_event(WsEvent::Message(WsMessage::Text(text.to_string())))
                }
                Ok(tungstenite::Message::Binary(data)) => {
                    on_event(WsEvent::Message(WsMessage::Binary(data.to_vec())))
                }
                Ok(tungstenite::Message::Ping(data)) => {
                    on_event(WsEvent::Message(WsMessage::Ping(data.to_vec())))
                }
                Ok(tungstenite::Message::Pong(data)) => {
                    on_event(WsEvent::Message(WsMessage::Pong(data.to_vec())))
                }
                Ok(tungstenite::Message::Close(frame)) => {
                    let _ = on_event(closed_event(frame));
                    ControlFlow::Break(())
                }
                Err(tungstenite::Error::ConnectionClosed | tungstenite::Error::AlreadyClosed) => {
                    let _ = on_event(WsEvent::Closed);
                    ControlFlow::Break(())
                }
                Ok(tungstenite::Message::Frame(_)) => ControlFlow::Continue(()),
                Err(tungstenite::Error::Io(err))
                    if matches!(
                        err.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    ControlFlow::Continue(())
                }
                Err(err) => return Err(format!("read: {err}")),
            };
            if control.is_break() {
                socket.close(None).ok();
                return Ok(());
            }
        }
    }

    #[cfg(test)]
    mod security_tests;
    #[cfg(test)]
    mod tests;
}
