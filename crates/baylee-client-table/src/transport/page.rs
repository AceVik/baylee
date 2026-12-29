//! What the page adds to its browser's own requests and sockets.

/// Whether a server's pings are told of: a browser answers them by itself and says
/// nothing, so silence on a socket means nothing there.
pub const HEARS_PINGS: bool = false;

/// Whether a socket can be dialled with a header of ours. A browser sends its own
/// and no other, so what lets a page in goes in the socket's first message.
pub const CARRIES_HEADERS: bool = false;

/// A request whose answer is of no use past `limit` bytes. The browser holds
/// what it receives and hands it over whole, so a longer one is dropped here
/// before anything is made of it.
pub fn fetch_limited(
    request: ehttp::Request,
    limit: usize,
    on_done: impl 'static + Send + FnOnce(ehttp::Result<ehttp::Response>),
) {
    ehttp::fetch(request, move |answer| {
        on_done(answer.and_then(|response| {
            if response.bytes.len() > limit {
                return Err("The answer is too long.".to_owned());
            }
            Ok(response)
        }));
    });
}

/// Does `then` a second from now: a server that is not ready yet is asked
/// again.
pub fn in_a_second(then: impl 'static + Send + FnOnce()) {
    wasm_bindgen_futures::spawn_local(async move {
        crate::beside::after(std::time::Duration::from_secs(1)).await;
        then();
    });
}

/// One bounded snapshot, so a continuously sending peer cannot keep a UI
/// drain loop alive indefinitely. The browser supplies its own frame buffers.
pub fn drain_socket(receiver: &ewebsock::WsReceiver) -> Vec<ewebsock::WsEvent> {
    std::iter::from_fn(|| receiver.try_recv())
        .take(256)
        .collect()
}

/// The half of a socket that sends. The browser's own belongs to the thread
/// that opened it, and what the game keeps must not: this one says so and
/// checks it, and a page has no other thread.
pub type WsSender = send_wrapper::SendWrapper<ewebsock::WsSender>;

/// Opens a WebSocket. The browser says which page asks for it (`Origin`), and
/// sends no other header of ours.
///
/// # Errors
/// Not an address the browser opens a socket at.
pub fn ws_connect(
    url: impl Into<String>,
    options: ewebsock::Options,
) -> Result<(WsSender, ewebsock::WsReceiver), String> {
    let (sender, receiver) = ewebsock::connect(url, options)?;
    Ok((WsSender::new(sender), receiver))
}

/// As the installed client dials with a bearer, which no page can
/// ([`CARRIES_HEADERS`]).
///
/// # Errors
/// Always.
pub fn ws_connect_with_bearer(
    _: impl Into<String>,
    _: zeroize::Zeroizing<String>,
    _: ewebsock::Options,
) -> Result<(WsSender, ewebsock::WsReceiver), String> {
    Err("a browser sends no header with a socket".to_owned())
}
