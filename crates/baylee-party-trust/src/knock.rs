//! The guest's half of the code exchange.
//!
//! Three messages: the guest's knock, the host's answer, the guest's proof.
//! Each has one exact length, so nothing here allocates by what a peer says.

use crate::{HostId, JoinCode, TrustError};
use central_crypto::Context;
use central_crypto::opaque::Login;
use uuid::Uuid;

/// The longest message of the exchange. The host's answer is the longest; a
/// reader may refuse anything above this unread.
pub const MAX_MESSAGE: usize = 512;

/// Which code of which party: the host changes the code during an evening,
/// and an exchange begun under the old one must not end under the new.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Door {
    /// The party (`UUIDv7`).
    pub party: Uuid,
    /// Counts the party's codes, from 1.
    pub round: u64,
}

/// What both sides bind the exchange to. The host's identity is the part that
/// stops a machine in the middle: each side puts in the key it knows.
pub(crate) fn context(host: HostId, door: Door) -> Result<Context, TrustError> {
    Context::new(*host.as_bytes(), *door.party.as_bytes(), door.round)
        .map_err(|_| TrustError::Malformed)
}

/// A guest at the door, with the code typed and the proof still to give.
pub struct Knock(Login);

impl Knock {
    /// Begins the exchange with the host whose key this connection presented
    /// ([`crate::tls::presented`]). Returns the first message.
    ///
    /// # Errors
    /// [`TrustError::Malformed`] for a door no party has.
    pub fn start(code: &JoinCode, host: HostId, door: Door) -> Result<(Self, Vec<u8>), TrustError> {
        let (login, message) = Login::start(code.digits().to_string(), context(host, door)?)
            .map_err(|_| TrustError::Malformed)?;
        Ok((Self(login), message))
    }

    /// Checks the host's answer and returns the proof for it.
    ///
    /// Success means that the other end of the connection holds this very
    /// code's record for this very key: it is the host whose screen shows it.
    /// On failure nothing may be sent, and the connection is closed.
    ///
    /// Slow on purpose (Argon2id, 64 MiB): call it off the frame's thread.
    ///
    /// # Errors
    /// [`TrustError::Refused`] for a wrong code and for a wrong host alike.
    pub fn finish(self, answer: &[u8]) -> Result<Vec<u8>, TrustError> {
        self.0
            .finish(answer)
            .map(|result| result.finalization)
            .map_err(|_| TrustError::Refused)
    }
}
