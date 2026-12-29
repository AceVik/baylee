//! What a gateway answers a sign-in with.
use crate::Error;
use zeroize::Zeroize;

/// A gateway turned a token away: the error, and the body it said that with,
/// for a caller that reads refusals. Read by nothing here.
#[derive(Debug)]
pub struct Turned {
    /// What the status comes to, or what failed before there was one.
    pub error: Error,
    /// The answer's body, at most [`MOST_SAID`] bytes and one more.
    pub said: Vec<u8>,
}

impl From<Error> for Turned {
    fn from(error: Error) -> Self {
        Self {
            error,
            said: Vec::new(),
        }
    }
}

/// Gateway-local session response. Central account credentials are never represented here.
#[derive(serde::Deserialize)]
pub struct Admission {
    /// Gateway bearer token; wiped on drop unless moved into the authenticated local session.
    pub token: String,
    /// Legacy private username, absent for a projection on a different gateway.
    pub username: Option<String>,
    /// Whether the gateway's terms in force still need this account's
    /// acceptance (at Central, for a Central account).
    pub terms_stale: Option<bool>,
    /// Seconds until this bearer wants renewing, which the gateway counts so
    /// that this machine's clock does not come into it.
    #[serde(default)]
    pub renew_in: Option<u64>,
}

impl Drop for Admission {
    fn drop(&mut self) {
        self.token.zeroize();
        self.username.zeroize();
    }
}

/// A capability for the human seat of an official challenge, never Debug-printed.
#[derive(serde::Deserialize)]
pub struct ChallengeSeat {
    /// Claimed game `UUIDv7`.
    pub game_id: String,
    /// Human seat, always zero.
    pub seat: u32,
    /// Short-lived game capability.
    #[serde(deserialize_with = "seat_secret")]
    pub seat_token: zeroize::Zeroizing<String>,
}

pub(crate) fn seat_secret<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<zeroize::Zeroizing<String>, D::Error> {
    <String as serde::Deserialize>::deserialize(deserializer).map(zeroize::Zeroizing::new)
}
