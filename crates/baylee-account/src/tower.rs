//! The account's dedicated Tower connection; strict TLS and no arbitrary destination.
use crate::{Endpoint, Error, TowerHttp, said::validate_response};
use baylee_tower_api::{self as api, Request, Response};
use std::io::Read;

impl TowerHttp {
    pub(crate) fn belongs_to(&self, central: &Endpoint, account: [u8; 16]) -> bool {
        crate::clerk::wire::same(&self.central, central) && self.account == account
    }

    /// Send a bounded owner choice. Keep its request UUID after an ambiguous failure;
    /// asking again under a renewed credential must use the same exact request.
    /// No automatic retry, redirect, cookie or alternate-origin fallback occurs.
    /// # Errors
    /// Revoked access, changed state, current terms, capacity or transport failure.
    pub fn exchange(&self, request: &Request) -> Result<Response, Error> {
        let body = serde_json::to_vec(request).map_err(|_| Error::Rejected)?;
        if body.len() > api::MAX_REQUEST_BYTES {
            return Err(Error::Rejected);
        }
        let mut response = self
            .agent
            .post(format!("{}{}", self.grant.origin, api::PLAYER_PATH))
            .header("Content-Type", "application/json")
            .header(api::VERSION_HEADER, api::VERSION)
            .header("Authorization", self.grant.token.bearer().as_str())
            .send(body.as_slice())
            .map_err(|_| Error::Unavailable)?;
        if let Some(error) = crate::http::status_error(response.status().as_u16()) {
            return Err(error);
        }
        if response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            != Some("application/json")
            || response
                .headers()
                .get(api::VERSION_HEADER)
                .and_then(|v| v.to_str().ok())
                != Some(api::VERSION)
        {
            return Err(Error::Rejected);
        }
        let mut bytes = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take((api::MAX_RESPONSE_BYTES + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|_| Error::Unavailable)?;
        if bytes.len() > api::MAX_RESPONSE_BYTES {
            return Err(Error::Rejected);
        }
        let response: Response = serde_json::from_slice(&bytes).map_err(|_| Error::Rejected)?;
        validate_response(request, &response, self.development)?;
        Ok(response)
    }
}

#[cfg(test)]
mod tests;
