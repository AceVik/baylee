//! Portable private deck submission to a single assigned game host.
use super::{Error, GatewayHttp};
use crate::{RankedDeck, RankedSeat};

impl GatewayHttp {
    /// `POST /ranked/check`, without a session.
    ///
    /// # Errors
    /// A gateway that cannot tell, does not know the route or is away.
    pub fn check_ranked_deck<T: serde::de::DeserializeOwned>(
        &self,
        deck: &RankedDeck,
    ) -> Result<T, Error> {
        let bytes = zeroize::Zeroizing::new(central_api::encode(deck)?);
        let response = self
            .agent
            .post(format!("{}/ranked/check", self.origin))
            .config()
            // A player waits for it, and the queue does without an answer.
            .timeout_global(Some(std::time::Duration::from_secs(4)))
            .build()
            .header("Content-Type", "application/json")
            .send(bytes.as_slice())
            .map_err(|_| Error::Unavailable)?;
        crate::http::decode_response(response)
    }
}

impl RankedSeat {
    pub(crate) fn validate(&self) -> Result<(), Error> {
        if self.seat > 1
            || self.game_id.get_version_num() != 7
            || self.game_id.get_variant() != uuid::Variant::RFC4122
            || self.seat_token.len() != 64
            || !self
                .seat_token
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(Error::Rejected);
        }
        Ok(())
    }
}
