//! A connection of its own for calls, to the signed-in Central endpoint.
//!
//! Who is called wants to hear of it at once, so what a call has to say does
//! not queue behind the account's other work.

use std::time::Duration;

use central_api::call::{CallRequest, CallResponse};
use zeroize::Zeroizing;

use crate::{Account, Error, http, wire};

/// What a call waits for may take so long at most.
const PATIENT: Duration = Duration::from_secs(8);

/// Made on the account's worker and used on the calls' own thread.
pub struct Link {
    bearer: Zeroizing<String>,
    agent: ureq::Agent,
    origin: String,
}

impl Account {
    /// A connection for calls, without the account's keys.
    #[must_use]
    pub fn call_link(&self) -> Option<Link> {
        Some(Link {
            agent: http::agent_for_files(self.http.endpoint().is_deployed(), PATIENT),
            origin: self.endpoint_origin().trim_end_matches('/').into(),
            bearer: self.bearer_header()?,
        })
    }
}

impl Link {
    /// Asks Central once.
    ///
    /// # Errors
    /// `Conflict` if a friend's devices are others now, `Busy` if it is asked
    /// too often, `Unavailable` without an answer, and `Rejected` for what may
    /// not be, which is also what a Central without calls says.
    pub fn ask(&self, request: CallRequest) -> Result<CallResponse, Error> {
        let request = wire::Request::Call { request };
        let bytes = Zeroizing::new(central_api::encode(&request)?);
        let response = self
            .agent
            .post(format!("{}/v1/native", self.origin))
            .header("Content-Type", "application/json")
            .header("Authorization", self.bearer.as_str())
            .header(central_api::PROTOCOL_HEADER, central_api::PROTOCOL_VERSION)
            .send(bytes.as_slice())
            .map_err(|_| Error::Unavailable)?;
        match http::decode_response(response)? {
            wire::Response::Call { response } => Ok(response),
            _ => Err(Error::Rejected),
        }
    }

    /// Where a path of Central's is reached by a web socket: `http` becomes
    /// `ws`, `https` becomes `wss`.
    #[must_use]
    pub fn socket(&self, path: &str) -> Option<String> {
        socket(&self.origin, path)
    }
}

fn socket(origin: &str, path: &str) -> Option<String> {
    let plain = path.starts_with("/v1/")
        && path
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"/-_".contains(&b));
    plain.then(|| Some(format!("ws{}{path}", origin.strip_prefix("http")?)))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_socket_stays_at_centrals_address() {
        let at = |path| socket("https://central.example", path);
        assert_eq!(
            at("/v1/call/relay"),
            Some("wss://central.example/v1/call/relay".into())
        );
        for path in [
            "",
            "call",
            "//evil.example/v1/",
            "/v1/../x",
            "/v1/a?b",
            "/v1/@x",
        ] {
            assert_eq!(at(path), None, "{path}");
        }
        assert_eq!(
            socket("http://127.0.0.1:8788", "/v1/ws"),
            Some("ws://127.0.0.1:8788/v1/ws".into())
        );
    }
}
