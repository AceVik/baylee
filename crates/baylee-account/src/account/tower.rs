use super::{Account, Error, gateway_refusal};
use crate::{TowerHttp, TowerPlay};
use baylee_tower_api::{Location, Request, Response};
use uuid::Uuid;

impl Account {
    /// Read permanent Tower accomplishments directly from Central, even while
    /// the live Tower service is unavailable.
    /// # Errors
    /// Missing/expired session, invalid response or unavailable Central.
    pub fn tower_award_progress(&self) -> Result<central_api::tower_awards::Progress, Error> {
        self.session.tower_award_progress(&self.http)
    }

    /// Everything this account has earned, in Central's own order.
    /// # Errors
    /// `Rejected` from a Central that has no such question; missing or
    /// expired session, invalid response or unavailable Central.
    pub fn own_awards(&self) -> Result<central_api::awards::Awards, Error> {
        self.session.own_awards(&self.http)
    }

    /// A page of this account's own ranked games, newest first.
    /// # Errors
    /// `Rejected` from a Central that has no such question; missing or
    /// expired session, invalid response or unavailable Central.
    pub fn own_games(
        &self,
        after: Option<central_api::games::GameCursor>,
    ) -> Result<central_api::games::GamePage, Error> {
        self.session.own_games(&self.http, after)
    }

    /// Export a bounded own-account page of confirmed permanent Tower receipts.
    /// # Errors
    /// Missing/expired session, invalid cursor/response or unavailable Central.
    pub fn tower_award_export(
        &self,
        after: Option<[u8; 16]>,
    ) -> Result<central_api::tower_awards::Export, Error> {
        self.session.tower_award_export(&self.http, after)
    }
    /// Open the distinct Tower origin delegated by Central. No gateway chooses it
    /// or receives this credential. Refresh this handle after its five-minute expiry.
    /// Like all account methods, run on the client's worker, never the render thread.
    /// # Errors
    /// Missing restoration/terms, unavailable service or refused identity delegation.
    pub fn tower(&self) -> Result<TowerHttp, Error> {
        let grant = self.session.tower_token(&self.http)?;
        TowerHttp::new(self.http.endpoint(), self.session.identity().account, grant)
    }

    /// Start/resume only the current global assignment, including another gateway.
    /// The caller supplies no destination. Central issues a separate gateway-audience
    /// admission, then a fresh authority read binds the returned seat to this run.
    /// Reuse this account's open Tower handle so starting a game does not rotate its
    /// shop credential. Run on the account worker; retry an ambiguous failure with
    /// the same run, refreshing the handle only when its access needs renewal.
    /// # Errors
    /// Missing/foreign assignment, changed execution, terms or transport refusal.
    pub fn play_tower(&self, tower: &TowerHttp, run: Uuid) -> Result<TowerPlay, Error> {
        if !tower.belongs_to(self.http.endpoint(), self.session.identity().account) {
            return Err(Error::Rejected);
        }
        let before = locate(tower, run)?;
        let selected = before.host.ok_or(Error::Conflict)?;
        let (admission, seat) = self.tower_seat(&selected.origin, run)?;
        let after = locate(tower, run)?;
        TowerPlay::confirmed(run, &selected, admission, seat, &after)
    }

    /// The gateway's part of [`Self::play_tower`]: its login and the seat in `run`.
    /// A page's game asks the Tower where to go by the page's own socket, before
    /// this and again after it ([`TowerPlay::confirmed`]).
    /// # Errors
    /// A gateway Central does not vouch for, terms or transport refusal.
    pub fn tower_seat(
        &self,
        origin: &str,
        run: Uuid,
    ) -> Result<(crate::Admission, crate::TowerSeat), Error> {
        let (gateway, token) = self.gateway_token(origin)?;
        let admission = gateway
            .admit(&token)
            .map_err(|turned| gateway_refusal(turned.error))?;
        let seat = gateway
            .tower_play(&admission.token, run)
            .map_err(gateway_refusal)?;
        Ok((admission, seat))
    }
}

fn locate(tower: &TowerHttp, run: Uuid) -> Result<Location, Error> {
    let Response::Location { location } = tower.exchange(&Request::Locate { run })? else {
        return Err(Error::Rejected);
    };
    Ok(location)
}
