//! Admission-only transport. This type deliberately has no password-bearing operation.
pub use crate::said::{Admission, ChallengeSeat, Turned};
use crate::{Error, SignedToken};
use std::io::Read as _;

#[cfg(feature = "client")]
#[path = "gateway/deck_import.rs"]
mod deck_import;

#[cfg(feature = "client")]
#[path = "gateway/event_art.rs"]
mod event_art;
#[path = "gateway/player_replays.rs"]
mod player_replays;
#[cfg(feature = "client")]
#[path = "gateway/published_deck.rs"]
mod published_deck;
#[cfg(feature = "client")]
#[path = "gateway/ranked.rs"]
mod ranked;

#[cfg(feature = "client")]
#[path = "gateway/manage.rs"]
mod manage;
#[cfg(feature = "client")]
pub use event_art::Eyes;
#[cfg(feature = "client")]
pub(crate) use manage::listed;
#[cfg(feature = "client")]
pub use manage::{Administration, Following, ListedGateway, Reading, Refusal};

#[cfg(feature = "client")]
#[path = "gateway/tower.rs"]
mod tower;

/// The most of a gateway's refusal that is read (`docs/protocol/connecting.md`
/// §"Refusals").
const MOST_SAID: u64 = 1024;

/// What a sign-in or a refresh sends a gateway.
#[derive(serde::Serialize)]
struct Presented<'a> {
    token: &'a SignedToken,
}

/// Strict transport for a centrally approved gateway audience.
/// Construction validates syntax; only Central can issue an admission ticket for the origin.
#[derive(Clone)]
pub struct GatewayHttp {
    origin: String,
    agent: ureq::Agent,
}

impl GatewayHttp {
    /// Start or resume an owned Central reservation over the strict gateway transport.
    /// # Errors
    /// Invalid identities, transport failure, refused claim or malformed capability.
    pub fn challenge_play(&self, bearer: &str, attempt: [u8; 16]) -> Result<ChallengeSeat, Error> {
        let attempt = uuid::Uuid::from_bytes(attempt);
        if attempt.get_version_num() != 7 {
            return Err(Error::Rejected);
        }
        let response = self
            .agent
            .post(format!("{}/challenges/{attempt}/play", self.origin))
            .header("Authorization", &format!("Bearer {bearer}"))
            .send_empty()
            .map_err(|_| Error::Unavailable)?;
        if let Some(error) = crate::http::status_error(response.status().as_u16()) {
            return Err(error);
        }
        let seat: ChallengeSeat = crate::http::decode_response(response)?;
        if seat.seat != 0
            || uuid::Uuid::parse_str(&seat.game_id).is_err()
            || seat.seat_token.len() != 64
            || !seat.seat_token.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err(Error::Rejected);
        }
        Ok(seat)
    }
    /// The gateway at `origin`, by the rules of the Central at `central`: an `https`
    /// one beside live or staging, a loopback one beside a local. A name of another
    /// deployment is refused, whoever gave it: what is signed in here sends it nothing.
    ///
    /// # Errors
    /// As [`GatewayHttp::live`] and [`GatewayHttp::development`], and another
    /// deployment's name.
    pub fn beside(central: &crate::Endpoint, origin: &str) -> Result<Self, Error> {
        if central.is_foreign(origin) {
            return Err(Error::Rejected);
        }
        Self::new(origin, !central.is_deployed())
    }

    /// Validated HTTPS origin, with certificate verification and redirects disabled.
    ///
    /// # Errors
    /// Rejects noncanonical origins, credentials, paths and insecure schemes.
    pub fn live(origin: &str) -> Result<Self, Error> {
        Self::new(origin, false)
    }

    /// Explicit numeric-loopback development fixture, never inferred from a live URL.
    ///
    /// # Errors
    /// Rejects every origin outside the strict development endpoint policy.
    pub fn development(origin: &str) -> Result<Self, Error> {
        Self::new(origin, true)
    }

    fn new(origin: &str, development: bool) -> Result<Self, Error> {
        central_api::gateway::validate_origin(origin, development)?;
        Ok(Self {
            origin: origin.into(),
            agent: crate::http::agent(!development),
        })
    }

    /// Trade a gateway token for a session here. The caller obtains the token
    /// from the trusted Central session; it is good at this gateway alone.
    ///
    /// # Errors
    /// Rejects an invalid token, transport failure and non-success responses.
    pub fn admit(&self, token: &SignedToken) -> Result<Admission, Turned> {
        self.present("/auth/central/login", token)
    }

    /// Carry a session this gateway holds on with a later gateway token, for
    /// a new bearer. A gateway that does not hold it, as after its restart,
    /// refuses, and the client signs in with [`GatewayHttp::admit`].
    ///
    /// # Errors
    /// As [`GatewayHttp::admit`].
    pub fn refresh(&self, token: &SignedToken) -> Result<Admission, Error> {
        self.present("/auth/central/refresh", token)
            .map_err(|turned| turned.error)
    }

    fn present(&self, path: &str, token: &SignedToken) -> Result<Admission, Turned> {
        let bytes = zeroize::Zeroizing::new(central_api::encode(&Presented { token })?);
        let mut response = self
            .agent
            .post(format!("{}{path}", self.origin))
            .header("Content-Type", "application/json")
            .send(bytes.as_slice())
            .map_err(|_| Error::Unavailable)?;
        if let Some(error) = crate::http::status_error(response.status().as_u16()) {
            let mut said = Vec::new();
            let body = response.body_mut().as_reader();
            let _ = body.take(MOST_SAID + 1).read_to_end(&mut said);
            return Err(Turned { error, said });
        }
        let admission: Admission = crate::http::decode_response(response)?;
        if admission.token.len() != 64
            || !admission
                .token
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
            || admission.username.as_ref().is_some_and(|username| {
                username.is_empty() || username.len() > 96 || username.chars().any(char::is_control)
            })
        {
            return Err(Error::Rejected.into());
        }
        Ok(admission)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admission_origin_cannot_downgrade_or_smuggle_an_alternate_destination() {
        assert!(GatewayHttp::live("https://registered.example").is_ok());
        for origin in [
            "http://registered.example",
            "http://127.0.0.1:5555",
            "https://u@registered.example",
            "https://registered.example/path",
            "https://registered.example?next=x",
            "https://REGISTERED.example",
            "https://registered.example/",
        ] {
            assert!(GatewayHttp::live(origin).is_err(), "{origin}");
        }
        assert!(GatewayHttp::development("http://127.0.0.1:5555").is_ok());
        assert!(GatewayHttp::development("https://registered.example").is_err());
    }
    /// No credential of one deployment goes to a name of the other, whoever gave it.
    #[test]
    fn a_gateway_of_the_other_deployment_is_never_dialled() {
        use central_api::{Deployment, Endpoint};
        for (own, other) in [
            (Deployment::Live, Deployment::Staging),
            (Deployment::Staging, Deployment::Live),
        ] {
            let here = Endpoint::from(own);
            assert!(GatewayHttp::beside(&here, own.gateway()).is_ok());
            assert!(GatewayHttp::beside(&here, "https://registered.example").is_ok());
            assert!(GatewayHttp::beside(&here, "http://127.0.0.1:5555").is_err());
            for name in [other.gateway(), other.play(), other.tower()]
                .into_iter()
                .chain(other.gateway_aliases().iter().copied())
            {
                assert!(GatewayHttp::beside(&here, name).is_err(), "{own:?}: {name}");
            }
        }
        let local = Endpoint::development("http://127.0.0.1:4000").unwrap();
        assert!(GatewayHttp::beside(&local, "http://127.0.0.1:5555").is_ok());
        assert!(GatewayHttp::beside(&local, "https://registered.example").is_err());
    }
}
