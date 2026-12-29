//! The questions and orders of the administration's newer pages. The page says
//! where each goes and what is in it (`baylee_client_core::manage::asks`); this
//! door says only what became of it, status by status, because a gateway from
//! before a question answers it with `404` and that is no error to show.

use super::{Administration, MOST};
use serde_json::Value;
use std::io::Read as _;
use zeroize::Zeroizing;

/// The longest address of a question: its text and its bounds are the page's.
const LONGEST: usize = 2_048;

/// Why a gateway did not answer, or did not do as it was told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// `401`: the session or the right is over.
    Session,
    /// `400`: a text, a number or a moment it does not take.
    Unfit,
    /// `403`: Central's word is not for this very order.
    Unproven,
    /// `404`, `405` or `501`: it has no such page, or nothing of that name.
    Missing,
    /// `409`: the thing is not, or no longer, as the order takes it.
    Conflict,
    /// `429`: a budget is spent.
    Busy,
    /// `503` with a `Retry-After`: it is at work on the answer.
    Working,
    /// `500` or `503`: it is there and could not.
    Failed,
    /// No answer that can be used.
    Unavailable,
}

const fn refused(status: u16) -> Option<Refusal> {
    match status {
        200 | 202 | 204 => None,
        400 | 422 => Some(Refusal::Unfit),
        401 => Some(Refusal::Session),
        403 => Some(Refusal::Unproven),
        404 | 405 | 501 => Some(Refusal::Missing),
        409 => Some(Refusal::Conflict),
        429 => Some(Refusal::Busy),
        500 | 503 => Some(Refusal::Failed),
        _ => Some(Refusal::Unavailable),
    }
}

/// Whether `path` stays within the administration: what is typed into it is
/// percent-encoded, so nothing else than these signs is in it.
fn within(path: &str) -> bool {
    let place = path.split('?').next().unwrap_or_default();
    path.len() <= LONGEST
        && place.starts_with("/manage/")
        && !place.contains("..")
        && path.bytes().all(|byte| {
            byte.is_ascii_alphanumeric()
                || matches!(
                    byte,
                    b'/' | b'-' | b'_' | b'.' | b'~' | b'?' | b'&' | b'=' | b'%' | b'+' | b'*'
                )
        })
}

impl Administration {
    /// The answer to the question at `path`, as JSON.
    ///
    /// # Errors
    /// With what the gateway said.
    pub fn ask(&self, path: &str) -> Result<Vec<u8>, Refusal> {
        if !within(path) {
            return Err(Refusal::Unfit);
        }
        let mut response = self
            .http
            .agent
            .get(format!("{}{path}", self.http.origin))
            .header("Authorization", self.header().as_str())
            .call()
            .map_err(|_| Refusal::Unavailable)?;
        let later = response.headers().contains_key("Retry-After");
        match refused(response.status().as_u16()) {
            Some(Refusal::Failed) if later => return Err(Refusal::Working),
            Some(refusal) => return Err(refusal),
            None => {}
        }
        let mut body = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take(MOST + 1)
            .read_to_end(&mut body)
            .map_err(|_| Refusal::Unavailable)?;
        if body.len() as u64 > MOST {
            return Err(Refusal::Unavailable);
        }
        Ok(body)
    }

    /// Gives the order at `path`. `body` holds Central's word for it, so it is
    /// wiped once it is sent.
    ///
    /// # Errors
    /// With what the gateway said.
    pub fn order(&self, path: &str, body: &Value) -> Result<(), Refusal> {
        if !within(path) {
            return Err(Refusal::Unfit);
        }
        let bytes = Zeroizing::new(serde_json::to_vec(body).map_err(|_| Refusal::Unavailable)?);
        let response = self
            .http
            .agent
            .post(format!("{}{path}", self.http.origin))
            .header("Content-Type", "application/json")
            .header("Authorization", self.header().as_str())
            .send(bytes.as_slice())
            .map_err(|_| Refusal::Unavailable)?;
        refused(response.status().as_u16()).map_or(Ok(()), Err)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::answering;
    use super::*;

    #[test]
    fn a_question_stays_within_the_administration() {
        for path in [
            "/manage/players?q=ada%231001&offset=50",
            "/manage/cards/blocks",
            "/manage/cards?q=who..*",
            "/manage/games?kind=room&day=2026-12-24",
        ] {
            assert!(within(path), "{path}");
        }
        for path in [
            "/auth/logout",
            "manage/live",
            "/manage/../auth/logout",
            "/manage/players?q=a b",
            "/manage/players?q=a#b",
            "/manage/live\r\nX: y",
        ] {
            assert!(!within(path), "{path}");
        }
        assert!(!within(&format!("/manage/{}", "a".repeat(LONGEST))));
    }

    #[test]
    fn each_status_is_told_apart_for_a_question_and_an_order() {
        let said = |status: &str| {
            let head = format!("HTTP/1.1 {status} x");
            &*format!("{head}\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}").leak()
        };
        for (status, refusal) in [
            ("400", Refusal::Unfit),
            ("401", Refusal::Session),
            ("403", Refusal::Unproven),
            ("404", Refusal::Missing),
            ("405", Refusal::Missing),
            ("422", Refusal::Unfit),
            ("501", Refusal::Missing),
            ("409", Refusal::Conflict),
            ("429", Refusal::Busy),
            ("500", Refusal::Failed),
            ("502", Refusal::Unavailable),
            ("503", Refusal::Failed),
        ] {
            let (open, served) = answering(vec![said(status), said(status)]);
            assert_eq!(open.ask("/manage/sets"), Err(refusal), "{status}");
            let order = open.order("/manage/announcements", &serde_json::json!({}));
            assert_eq!(order, Err(refusal), "{status}");
            served.join().expect("the gateway");
        }
    }

    /// A sum takes longer than anybody waits for it (`docs/protocol.md`).
    #[test]
    fn a_gateway_still_at_work_is_no_gateway_that_failed() {
        let (open, served) = answering(vec![
            "HTTP/1.1 503 x\r\nRetry-After: 5\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}",
        ]);
        let sum = open.ask("/manage/statistics/balance?days=365");
        assert_eq!(sum, Err(Refusal::Working));
        served.join().expect("the gateway");
    }

    #[test]
    fn an_order_is_done_without_a_word_in_return() {
        let (open, served) = answering(vec![
            "HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n",
            "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n[]",
        ]);
        let body = serde_json::json!({"token": "a.b.c", "text": "soon"});
        assert_eq!(open.order("/manage/games/g-1/say", &body), Ok(()));
        assert_eq!(open.ask("/manage/sets"), Ok(b"[]".to_vec()));
        let heard = served.join().expect("the gateway");
        assert!(heard.starts_with("POST /manage/games/g-1/say "), "{heard}");
        assert!(heard.contains("Bearer admin-bearer"));
        assert!(heard.contains(r#""text":"soon""#));
        assert!(heard.contains("GET /manage/sets "));
    }

    #[test]
    fn an_answer_beyond_all_bounds_is_none() {
        let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n", MOST + 1);
        let body = "x".repeat(usize::try_from(MOST).unwrap() + 1);
        let answer: &str = format!("{head}Connection: close\r\n\r\n{body}").leak();
        let (open, served) = answering(vec![answer]);
        assert_eq!(open.ask("/manage/sets"), Err(Refusal::Unavailable));
        served.join().expect("the gateway");
    }
}
