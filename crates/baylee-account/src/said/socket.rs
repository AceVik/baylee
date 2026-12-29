use zeroize::Zeroizing;

/// Where Baylee's own page opens a socket of its session's, and what it shows
/// there. A page can send no header with a socket, and nothing secret belongs in
/// an address, so the ticket is the socket's first message.
pub struct TicketedSocket {
    /// The `ws` or `wss` address.
    pub url: String,
    /// One binary message, good once and for half a minute.
    pub ticket: Zeroizing<String>,
}
