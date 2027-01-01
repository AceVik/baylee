//! The way to the Tower and a seat in it.
use crate::{
    Endpoint, Error,
    clerk::wire::{self, Crosses},
};
use baylee_tower_api::{self as api, Host, Request, Response};
use central_api::tower_access::Grant;
use uuid::Uuid;
use zeroize::Zeroizing;

/// Short-lived native Tower access, obtained only through [`crate::Account::tower`].
/// Never a Central session or gateway credential; deliberately not printable.
pub struct TowerHttp {
    pub(crate) grant: Grant,
    #[cfg(feature = "client")]
    pub(crate) agent: ureq::Agent,
    pub(crate) development: bool,
    pub(crate) central: Endpoint,
    pub(crate) account: [u8; 16],
}

/// Validated native socket destination and short-lived scoped Authorization value.
/// Deliberately not Debug/Serialize: credentials must not enter diagnostics.
pub struct TowerSocket {
    /// Canonical versioned WebSocket URL; contains no credential.
    pub url: String,
    /// What the socket shows to be let in: a header's value, moved into the
    /// client's existing strict TLS transport.
    pub shown: Zeroizing<String>,
    /// Whether that is the socket's first message instead, a page's ticket.
    pub first: bool,
    /// Scope expiry in Unix seconds; renew through the account worker.
    pub expires_at: i64,
    pub(crate) development: bool,
}

impl TowerSocket {
    /// A page's socket at the Tower Central names, opened by `ticket` at `now`.
    #[cfg(feature = "client")]
    pub(crate) fn by_ticket(
        central: &Endpoint,
        origin: &str,
        ticket: Zeroizing<String>,
        now: i64,
    ) -> Result<Self, Error> {
        /// How long Central lets a Tower token live, and with it the socket.
        const LASTS: i64 = 300;
        let development = !central.is_deployed();
        central_api::gateway::validate_origin(origin, development)?;
        if origin == central.origin() || !central.takes_tower(origin) {
            return Err(Error::Rejected);
        }
        Ok(Self {
            url: format!(
                "{}{}",
                origin.replacen("http", "ws", 1),
                api::socket::PAGE_PATH
            ),
            shown: ticket,
            first: true,
            expires_at: now.saturating_add(LASTS),
            development,
        })
    }

    /// Apply the HTTP adapter's exact response/destination checks to a socket reply.
    /// # Errors
    /// Wrong reply kind, foreign selection or invalid host destination.
    pub fn validate(&self, request: &Request, response: &Response) -> Result<(), Error> {
        validate_response(request, response, self.development)
    }
}

wire::record!(TowerSocket {
    url: String,
    shown: Zeroizing<String>,
    first: bool,
    expires_at: i64,
    development: bool,
});

impl TowerHttp {
    pub(crate) fn fields(&self) -> TowerWire {
        // Its token has no copy but the one that is written. Bytes that could
        // not be written do not read either.
        let grant = wire::write(&self.grant).unwrap_or_default();
        (self.central.clone().out(), self.account, grant.out())
    }

    /// Open the same delegated authority over the versioned native socket route.
    /// This does not dial or move the credential into a URL.
    #[must_use]
    pub fn websocket(&self) -> TowerSocket {
        let socket = self.origin().replacen("http", "ws", 1);
        TowerSocket {
            url: format!("{socket}{}", api::socket::PATH),
            shown: self.grant.token.bearer(),
            first: false,
            expires_at: self.grant.expires_at,
            development: self.development,
        }
    }
    pub(crate) fn new(central: &Endpoint, account: [u8; 16], grant: Grant) -> Result<Self, Error> {
        central_api::gateway::validate_origin(&grant.origin, !central.is_deployed())?;
        if grant.origin == central.origin() || !central.takes_tower(&grant.origin) {
            return Err(Error::Rejected);
        }
        Ok(Self {
            grant,
            #[cfg(feature = "client")]
            agent: crate::http::agent(central.is_deployed()),
            development: !central.is_deployed(),
            central: central.clone(),
            account,
        })
    }

    /// Canonical service origin, learned directly from the authenticated Central response.
    #[must_use]
    pub fn origin(&self) -> &str {
        &self.grant.origin
    }

    /// Unix seconds; refresh the handle through Central before expiry.
    #[must_use]
    pub const fn expires_at(&self) -> i64 {
        self.grant.expires_at
    }
}

/// The grant and whom it is for; the connection is made again.
impl Crosses for TowerHttp {
    type Wire = TowerWire;
    fn out(self) -> TowerWire {
        self.fields()
    }
    fn back((central, account, grant): TowerWire) -> Result<Self, Error> {
        let grant = wire::read(&Zeroizing::back(grant)?)?;
        Self::new(&Crosses::back(central)?, account, grant)
    }
}

pub(crate) type TowerWire = ((String, bool), [u8; 16], wire::Hidden<Vec<u8>>);

pub(crate) fn validate_response(
    request: &Request,
    response: &Response,
    development: bool,
) -> Result<(), Error> {
    if !matches!(
        (request, response),
        (Request::Cohorts { .. }, Response::Cohorts { .. })
            | (Request::Ranking { .. }, Response::Ranking { .. })
            | (Request::Listing { .. }, Response::Listing { .. })
            | (Request::Cohort { .. }, Response::Cohort { .. })
            | (Request::Locate { .. }, Response::Location { .. })
            | (Request::Hosts { .. }, Response::Hosts { .. })
            | (Request::Runs { .. }, Response::Runs { .. })
            | (
                Request::Run { .. }
                    | Request::Start { .. }
                    | Request::Command { .. }
                    | Request::Reserve { .. },
                Response::Run { .. }
            )
            | (Request::WithdrawEchoes {}, Response::Withdrawn {})
    ) {
        return Err(Error::Rejected);
    }
    if let (Request::Ranking { cohort, lane }, Response::Ranking { board }) = (request, response)
        && (board.cohort != *cohort || board.lane != *lane || !uuid7(*cohort) || !board.valid())
    {
        return Err(Error::Rejected);
    }
    if let (Request::Listing { revision, listed }, Response::Listing { listing }) =
        (request, response)
        && (revision.checked_add(1) != Some(listing.revision) || listing.listed != *listed)
    {
        return Err(Error::Rejected);
    }
    if let (Request::Locate { run }, Response::Location { location }) = (request, response) {
        validate_location(*run, location, development)?;
    }
    if let (Request::Cohort { cohort: expected }, Response::Cohort { cohort }) = (request, response)
        && (cohort.id != *expected || !uuid7(*expected))
    {
        return Err(Error::Rejected);
    }
    if let (
        Request::Hosts { run, before },
        Response::Hosts {
            run: returned,
            hosts,
        },
    ) = (request, response)
    {
        if run != returned || !uuid7(*run) || hosts.len() > api::PAGE_SIZE {
            return Err(Error::Rejected);
        }
        let mut prior = *before;
        for host in hosts {
            validate_host(host, development)?;
            if prior.is_some_and(|prior| host.id >= prior) {
                return Err(Error::Rejected);
            }
            prior = Some(host.id);
        }
    }
    Ok(())
}

pub(crate) fn validate_location(
    run: uuid::Uuid,
    location: &api::Location,
    development: bool,
) -> Result<(), Error> {
    use api::Phase;
    if location.run != run || !uuid7(run) || location.game.is_some_and(|id| !uuid7(id)) {
        return Err(Error::Rejected);
    }
    if let Some(host) = &location.host {
        validate_host(host, development)?;
        if !matches!(location.phase, Phase::Reserved | Phase::Playing)
            || (location.phase == Phase::Playing) != location.game.is_some()
        {
            return Err(Error::Rejected);
        }
    } else if location.game.is_some() {
        return Err(Error::Rejected);
    }
    Ok(())
}

fn uuid7(id: uuid::Uuid) -> bool {
    id.get_version_num() == 7 && id.get_variant() == uuid::Variant::RFC4122
}

fn validate_host(host: &api::Host, development: bool) -> Result<(), Error> {
    central_api::gateway::validate_origin(&host.origin, development)?;
    if !uuid7(host.id)
        || host.name.is_empty()
        || host.name.len() > 160
        || host.name.trim() != host.name
        || host.name.chars().any(char::is_control)
    {
        return Err(Error::Rejected);
    }
    Ok(())
}

/// Confirmed hosted Tower handover. Credentials stay separate and are never printable.
pub struct TowerPlay {
    /// The requested owned run.
    pub run: Uuid,
    /// Fresh approved destination, confirmed again after gateway admission/start.
    pub host: Host,
    /// Gateway-local login, never a Central or Tower bearer.
    pub admission: crate::Admission,
    /// Current human execution seat.
    pub seat: crate::TowerSeat,
}

impl TowerPlay {
    /// The seat a gateway gave, once the Tower says that the game is still where
    /// it was `selected`.
    ///
    /// # Errors
    /// `Conflict` when it is not.
    pub fn confirmed(
        run: Uuid,
        selected: &Host,
        admission: crate::Admission,
        seat: crate::TowerSeat,
        after: &api::Location,
    ) -> Result<Self, Error> {
        let host = still_there(selected, after, seat.game_id)?;
        Ok(Self {
            run,
            host,
            admission,
            seat,
        })
    }
}

fn still_there(selected: &Host, location: &api::Location, game: Uuid) -> Result<Host, Error> {
    let host = location.host.as_ref().ok_or(Error::Conflict)?;
    if location.phase != api::Phase::Playing
        || location.game != Some(game)
        || host.id != selected.id
        || host.origin != selected.origin
    {
        return Err(Error::Conflict);
    }
    Ok(host.clone())
}

/// The human capability returned by a hosted Tower execution. Never Debug-printed.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TowerSeat {
    /// Current execution transport identity, not the reservation UUID.
    pub game_id: Uuid,
    /// Human chair; the private Expert chair is never accepted here.
    pub seat: u32,
    /// Gateway-local seat capability, wiped on drop.
    #[serde(deserialize_with = "super::gateway::seat_secret")]
    pub seat_token: Zeroizing<String>,
    /// Optional navigation context from the common authenticated seat route.
    #[serde(default)]
    pub(crate) tower: Option<[u8; 16]>,
}

wire::record!(TowerSeat {
    game_id: Uuid,
    seat: u32,
    seat_token: Zeroizing<String>,
    tower: Option<[u8; 16]>,
});

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_tower_api::{Location, Phase};

    /// What opens a Tower goes to this deployment's: staging's stands at its own name
    /// and nowhere else, and live's never at one of staging's.
    #[test]
    fn a_tower_of_the_other_deployment_gets_no_ticket() {
        use central_api::Deployment;
        for (own, other) in [
            (Deployment::Live, Deployment::Staging),
            (Deployment::Staging, Deployment::Live),
        ] {
            let here = Endpoint::from(own);
            let granted = |origin: &str| {
                let grant = Grant {
                    origin: origin.into(),
                    token: central_api::Token::generate().unwrap(),
                    expires_at: 300,
                };
                TowerHttp::new(&here, [1; 16], grant).is_ok()
            };
            assert!(granted(own.tower()), "{own:?}");
            for name in [other.tower(), other.gateway(), other.central()] {
                assert!(!granted(name), "{own:?}: {name}");
            }
            #[cfg(feature = "client")]
            for (origin, opens) in [(own.tower(), true), (other.tower(), false)] {
                let ticket = Zeroizing::new("t".to_owned());
                let socket = TowerSocket::by_ticket(&here, origin, ticket, 0);
                assert_eq!(socket.is_ok(), opens, "{own:?}: {origin}");
            }
        }
    }

    #[test]
    fn a_gateway_seat_cannot_outlive_or_redirect_the_fresh_authority_assignment() {
        let host = Host {
            id: Uuid::now_v7(),
            name: "Approved".into(),
            origin: "https://approved.invalid".into(),
        };
        let game = Uuid::now_v7();
        let valid = Location {
            run: Uuid::now_v7(),
            revision: 4,
            phase: Phase::Playing,
            host: Some(host.clone()),
            game: Some(game),
        };
        assert_eq!(still_there(&host, &valid, game).unwrap(), host);
        assert!(still_there(&host, &valid, Uuid::now_v7()).is_err());
        let mut changed = valid.clone();
        changed.host.as_mut().unwrap().id = Uuid::now_v7();
        assert!(still_there(&host, &changed, game).is_err());
        changed = valid.clone();
        changed.host.as_mut().unwrap().origin = "https://different.invalid".into();
        assert!(still_there(&host, &changed, game).is_err());
        changed = valid.clone();
        changed.phase = Phase::Verifying;
        assert!(still_there(&host, &changed, game).is_err());
        changed = valid;
        changed.host = None;
        assert!(still_there(&host, &changed, game).is_err());
    }
}
