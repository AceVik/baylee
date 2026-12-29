//! A gateway's administration, as its administrator's client asks for it
//! (`docs/protocol.md` §"Administration from the client").
//!
//! The bearer is one of its own, in memory alone and wiped on drop. It opens
//! nothing but `/manage/…` and dies when the page that asked for it closes.
#[path = "manage/pages.rs"]
mod pages;

use super::{Admission, Error, GatewayHttp, Turned};
use crate::SignedToken;
use central_client as sdk;
use std::io::Read as _;
use zeroize::Zeroizing;

pub use pages::Refusal;

/// The largest answer that is read: an hour of samples and five hundred games
/// stay well below it.
const MOST: u64 = 4 * 1024 * 1024;

/// What an administrator's client reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading<'a> {
    /// The gateway's counts.
    Overview,
    /// Who is here, the tables, the engine hosts.
    Live,
    /// The samples taken after `since`, with the columns of `game`.
    Metrics {
        /// Unix seconds.
        since: Option<u64>,
        /// A game's id.
        game: Option<&'a str>,
    },
}

impl Reading<'_> {
    fn path(self) -> Result<String, Error> {
        Ok(match self {
            Self::Overview => "/manage/overview".to_owned(),
            Self::Live => "/manage/live".to_owned(),
            Self::Metrics { since, game } => {
                let mut query = Vec::new();
                if let Some(since) = since {
                    query.push(format!("since={since}"));
                }
                if let Some(game) = game {
                    query.push(format!("game={}", named(game)?));
                }
                format!("/manage/metrics?{}", query.join("&"))
            }
        })
    }
}

/// `game` as a path or a query may carry it: ids are letters, digits and `-`.
fn named(game: &str) -> Result<&str, Error> {
    let plain = !game.is_empty()
        && game.len() <= 64
        && game
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
    plain.then_some(game).ok_or(Error::Conflict)
}

/// What a status of this door says went wrong; `None` where it did as asked
/// (`202`: the engine was told, and ends the game a moment later). Only a `401`
/// says that the right or the session is over.
const fn refused(status: u16) -> Option<Error> {
    match status {
        200 | 202 => None,
        401 => Some(Error::Rejected),
        403 => Some(Error::TermsRequired),
        404 | 409 => Some(Error::Conflict),
        429 => Some(Error::Busy),
        central_api::UPDATE_REQUIRED_STATUS => Some(Error::UpdateRequired),
        _ => Some(Error::Unavailable),
    }
}

/// An open administrator's session at one gateway. Never Debug-printed.
pub struct Administration {
    http: GatewayHttp,
    bearer: Zeroizing<String>,
}

impl GatewayHttp {
    /// Trades an `admin` gateway token for an administrator's session here.
    ///
    /// # Errors
    /// As [`GatewayHttp::admit`].
    pub fn administer(self, token: &SignedToken) -> Result<Administration, Turned> {
        let admission = self.present("/auth/central/admin", token)?;
        Ok(Administration {
            bearer: bearer_of(admission),
            http: self,
        })
    }
}

fn bearer_of(mut admission: Admission) -> Zeroizing<String> {
    Zeroizing::new(std::mem::take(&mut admission.token))
}

/// What following a game unseen takes: a ticket for one socket. Never
/// Debug-printed.
#[derive(serde::Deserialize)]
pub struct Following {
    /// The ticket.
    #[serde(deserialize_with = "crate::said::seat_secret")]
    pub ticket: Zeroizing<String>,
    /// Whether the socket may be asked for every hidden card. A gateway of
    /// before they were shown does not say, and neither does one whose engine
    /// for this game is of that time.
    #[serde(default)]
    pub everything: bool,
    /// Why it may not, in the gateway's word: [`Self::switched_off`] reads the
    /// one that is not about the game. Absent where it may, and from a gateway
    /// of before it could be switched.
    #[serde(default)]
    pub withheld: Option<String>,
}

impl Following {
    /// Whether the gateway's operator has not switched the hidden cards on.
    #[must_use]
    pub fn switched_off(&self) -> bool {
        self.withheld.as_deref() == Some("switched_off")
    }
}

impl Administration {
    /// Carries the session on with a token Central just signed.
    ///
    /// # Errors
    /// As [`GatewayHttp::refresh`].
    pub fn renew(&mut self, token: &SignedToken) -> Result<(), Error> {
        self.bearer = bearer_of(self.http.refresh(token)?);
        Ok(())
    }

    /// One answer's JSON.
    ///
    /// # Errors
    /// `Rejected` when the right or the session ended, `Busy` past the
    /// gateway's budgets, `Unavailable` without an answer that can be used.
    pub fn read(&self, what: Reading<'_>) -> Result<Vec<u8>, Error> {
        let mut response = self
            .http
            .agent
            .get(format!("{}{}", self.http.origin, what.path()?))
            .header("Authorization", self.header().as_str())
            .call()
            .map_err(|_| Error::Unavailable)?;
        if let Some(error) = refused(response.status().as_u16()) {
            return Err(error);
        }
        let mut body = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take(MOST + 1)
            .read_to_end(&mut body)
            .map_err(|_| Error::Unavailable)?;
        if body.len() as u64 > MOST {
            return Err(Error::Unavailable);
        }
        Ok(body)
    }

    /// Ends `game`, telling its players `reason`. `token` is one Central
    /// signed for this at this moment.
    ///
    /// # Errors
    /// With what the gateway said: `Conflict` for a game that is over or
    /// cannot be ended from here, `Rejected` when the right ended.
    pub fn end_game(&self, game: &str, reason: &str, token: &SignedToken) -> Result<(), Turned> {
        #[derive(serde::Serialize)]
        struct Order<'a> {
            reason: &'a str,
            token: &'a SignedToken,
        }
        let path = format!("/manage/games/{}/close", named(game)?);
        self.post(&path, &Order { reason, token }).map(drop)
    }

    /// A ticket for an unseen spectator's socket at `game`, bought with a
    /// token Central signed for this at this moment.
    ///
    /// # Errors
    /// As [`Administration::end_game`].
    pub fn follow(&self, game: &str, token: &SignedToken) -> Result<Following, Turned> {
        let path = format!("/manage/games/{}/watch", named(game)?);
        let response = self.post(&path, &super::Presented { token })?;
        let following: Following =
            crate::http::decode_response(response).map_err(|_| Error::Unavailable)?;
        let ticket = following.ticket.as_bytes();
        if ticket.len() == 64 && ticket.iter().all(u8::is_ascii_hexdigit) {
            Ok(following)
        } else {
            Err(Error::Unavailable.into())
        }
    }

    /// Ends the session at the gateway, whose sockets go with it.
    pub fn leave(self) {
        let _ = self.post("/auth/logout", &serde_json::json!({}));
    }

    fn header(&self) -> Zeroizing<String> {
        Zeroizing::new(format!("Bearer {}", self.bearer.as_str()))
    }

    fn post(
        &self,
        path: &str,
        body: &impl serde::Serialize,
    ) -> Result<ureq::http::Response<ureq::Body>, Turned> {
        let bytes = Zeroizing::new(serde_json::to_vec(body).map_err(|_| Error::Unavailable)?);
        let mut response = self
            .http
            .agent
            .post(format!("{}{path}", self.http.origin))
            .header("Content-Type", "application/json")
            .header("Authorization", self.header().as_str())
            .send(bytes.as_slice())
            .map_err(|_| Error::Unavailable)?;
        if let Some(error) = refused(response.status().as_u16()) {
            let mut said = Vec::new();
            let body = response.body_mut().as_reader();
            let _ = body.take(super::MOST_SAID + 1).read_to_end(&mut said);
            return Err(Turned { error, said });
        }
        Ok(response)
    }
}

/// A gateway of Baylee Central's directory with what it says of itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedGateway {
    /// What its operator calls it.
    pub name: String,
    /// Its address.
    pub origin: String,
    /// The build it reported.
    pub version: String,
    /// Whether Central heard from it within its last 90 seconds.
    pub online: bool,
    /// Its own counts, where its operator lets it report them.
    pub activity: Option<central_api::gateway::GatewayActivity>,
}

/// How many pages of a hundred gateways are read at most.
const PAGES: usize = 5;

/// The directory with the gateways' own counts beside each entry.
pub(crate) fn listed(central: &impl sdk::Transport) -> Result<Vec<ListedGateway>, Error> {
    let mut listings = Vec::new();
    let mut figures = std::collections::BTreeMap::new();
    let mut after = None;
    for _ in 0..PAGES {
        let page = sdk::gateway_directory(central, after)?;
        // One page of the figures covers the same ids or fewer.
        for gateway in sdk::public_figures(central, after)?.gateways {
            figures.insert(gateway.id, gateway.activity);
        }
        let full = page.len() == 100;
        after = page.last().map(|gateway| gateway.id).or(after);
        listings.extend(page);
        if !full {
            break;
        }
    }
    Ok(listings
        .into_iter()
        .map(|gateway| ListedGateway {
            activity: figures.get(&gateway.id).copied(),
            name: gateway.metadata.name,
            version: gateway.metadata.version,
            origin: gateway.origin,
            online: gateway.online,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_games_id_never_leaves_its_place_in_an_address() {
        assert!(named("019f0000-0000-7000-8000-000000000001").is_ok());
        for id in ["", "../close", "a/b", "a?x=1", "a&game=b", "a b", "a%2f"] {
            assert_eq!(named(id), Err(Error::Conflict), "{id}");
        }
        assert_eq!(named(&"a".repeat(65)), Err(Error::Conflict));
        let metrics = |since, game| Reading::Metrics { since, game }.path();
        assert_eq!(
            metrics(Some(7), Some("g-1")).unwrap(),
            "/manage/metrics?since=7&game=g-1"
        );
        assert!(metrics(None, Some("g/1")).is_err());
    }

    /// A gateway that answers each of `answers` once and says what it was sent.
    pub(super) fn answering(
        answers: Vec<&'static str>,
    ) -> (Administration, std::thread::JoinHandle<String>) {
        use std::io::Write as _;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
        let origin = format!("http://{}", listener.local_addr().expect("its address"));
        let served = std::thread::spawn(move || {
            let mut heard = String::new();
            for answer in answers {
                let (mut socket, _) = listener.accept().expect("a request");
                let mut bytes = Vec::new();
                let mut piece = [0; 1024];
                loop {
                    let read = socket.read(&mut piece).expect("the request");
                    bytes.extend_from_slice(&piece[..read]);
                    let text = String::from_utf8_lossy(&bytes);
                    let whole = text.split_once("\r\n\r\n").is_some_and(|(head, body)| {
                        let length = head
                            .lines()
                            .filter_map(|line| line.split_once(':'))
                            .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                            .and_then(|(_, value)| value.trim().parse::<usize>().ok());
                        body.len() >= length.unwrap_or(0)
                    });
                    if whole || read == 0 {
                        break;
                    }
                }
                heard.push_str(&String::from_utf8_lossy(&bytes));
                heard.push('\n');
                socket.write_all(answer.as_bytes()).expect("the answer");
            }
            heard
        });
        let open = Administration {
            http: GatewayHttp::development(&origin).expect("a gateway"),
            bearer: Zeroizing::new("admin-bearer".to_owned()),
        };
        (open, served)
    }

    #[test]
    fn ending_a_game_carries_the_reason_and_a_fresh_token_and_hears_the_answer() {
        let (open, served) = answering(vec![
            "HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            "HTTP/1.1 409 Conflict\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}",
        ]);
        let token =
            serde_json::from_str::<SignedToken>(r#""aGVhZA.Ym9keQ.c2ln""#).expect("a token");
        assert!(open.end_game("g-1", "stuck", &token).is_ok(), "202 is done");
        let turned = open.end_game("g-1", "stuck", &token).unwrap_err();
        assert_eq!(turned.error, Error::Conflict);
        let heard = served.join().expect("the gateway");
        assert!(heard.starts_with("POST /manage/games/g-1/close "));
        assert!(heard.contains("Bearer admin-bearer"));
        assert!(heard.contains(r#"{"reason":"stuck","token":"aGVhZA.Ym9keQ.c2ln"}"#));
    }

    /// The hidden cards are offered by a word of the gateway's, and the
    /// silence of an older one is a no.
    #[test]
    fn a_gateway_says_whether_the_game_shows_everything() {
        let ticket = "ab".repeat(32);
        let said = |rest: &str| -> &'static str {
            let body = format!(r#"{{"ticket":"{ticket}"{rest}}}"#);
            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .leak()
        };
        for (rest, everything, switched_off) in [
            (r#","everything":true"#, true, false),
            (r#","everything":true,"withheld":null"#, true, false),
            (r#","everything":false"#, false, false),
            (
                r#","everything":false,"withheld":"before_update""#,
                false,
                false,
            ),
            (
                r#","everything":false,"withheld":"switched_off""#,
                false,
                true,
            ),
            ("", false, false),
        ] {
            let (open, served) = answering(vec![said(rest)]);
            let token = serde_json::from_str(r#""aGVhZA.Ym9keQ.c2ln""#).expect("a token");
            let following = open.follow("g-1", &token).expect("a ticket");
            assert_eq!(following.ticket.as_str(), ticket);
            assert_eq!(following.everything, everything, "{rest}");
            assert_eq!(following.switched_off(), switched_off, "{rest}");
            served.join().expect("the gateway");
        }
    }

    /// Whoever is told that their right is over loses the page: no other refusal
    /// may say so.
    #[test]
    fn only_a_refused_session_says_that_the_right_is_over() {
        let said = |status: &str| {
            let head = format!("HTTP/1.1 {status} x");
            let rest = "Content-Length: 2\r\nConnection: close\r\n\r\n{}";
            &*format!("{head}\r\n{rest}").leak()
        };
        for (status, error) in [
            ("401", Error::Rejected),
            ("403", Error::TermsRequired),
            ("404", Error::Conflict),
            ("409", Error::Conflict),
            ("429", Error::Busy),
            ("400", Error::Unavailable),
            ("413", Error::Unavailable),
            ("502", Error::Unavailable),
        ] {
            let (open, served) = answering(vec![said(status), said(status)]);
            let token = serde_json::from_str(r#""aGVhZA.Ym9keQ.c2ln""#).expect("a token");
            let turned = open.end_game("g-1", "stuck", &token).unwrap_err();
            assert_eq!(turned.error, error, "{status} to an order");
            assert_eq!(open.read(Reading::Live), Err(error), "{status} to a read");
            served.join().expect("the gateway");
        }
    }

    #[test]
    fn an_answer_beyond_all_bounds_is_none_and_ends_no_right() {
        let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n", MOST + 1);
        let body = "x".repeat(usize::try_from(MOST).unwrap() + 1);
        let answer: &str = format!("{head}Connection: close\r\n\r\n{body}").leak();
        let (open, served) = answering(vec![answer]);
        assert_eq!(open.read(Reading::Live), Err(Error::Unavailable));
        served.join().expect("the gateway");
    }
}
