//! A legacy gateway gets no new requests. A private edit lasts only for
//! the host's current chair and cannot override a server's response.
use super::{GameSummary, Lobby, LobbyRequest, Phrase};
use baylee_protocol::seating::{TeamNameCommand, TeamNameFault, TeamNames};

impl GameSummary {
    /// The applicable display labels, including an old gateway's private fallback.
    #[must_use]
    pub fn team_name_book(&self) -> Option<&TeamNames> {
        self.team_names.as_ref().or(self.local_team_names.as_ref())
    }

    /// None means to display the localized team number.
    #[must_use]
    pub fn team_name(&self, team: u8) -> Option<&str> {
        self.team_name_book()?.get(team)
    }

    /// Check the exact same edit as the server, without publishing it.
    ///
    /// # Errors
    /// The chair, membership, revision or label is no longer valid.
    pub fn renamed_team(&self, cmd: &TeamNameCommand) -> Result<TeamNames, TeamNameFault> {
        if self.state != "waiting" || self.rematch || !self.yours || self.mine().is_none() {
            return Err(TeamNameFault::Changed);
        }
        let mut next = self.team_name_book().cloned().unwrap_or_default();
        next.rename(cmd, self.seats.iter().filter_map(|s| s.team))?;
        Ok(next)
    }
}

impl Lobby {
    /// Use the gateway when it supplied labels. A legacy label never leaves
    /// this client, including on an HTTP error or a change of host.
    ///
    /// # Errors
    /// An edit on a different room, revision or transport is stale.
    pub fn rename_team(
        &mut self,
        room: &str,
        shared: bool,
        command: TeamNameCommand,
    ) -> Result<Option<LobbyRequest>, TeamNameFault> {
        if self.busy
            || !self.has_a_performer()
            || self.awaiting.as_ref().is_none_or(|h| h.game_id != room)
        {
            return Err(TeamNameFault::Changed);
        }
        let game = self
            .games
            .iter_mut()
            .find(|g| g.id == room && g.team_names.is_some() == shared)
            .ok_or(TeamNameFault::Changed)?;
        let next = game.renamed_team(&command)?;
        if !shared {
            game.local_team_names = Some(next);
            return Ok(None);
        }
        self.busy = true;
        self.note(Phrase::ArrangingTable);
        Ok(Some(LobbyRequest::RenameTeam {
            game_id: room.into(),
            command,
        }))
    }

    pub(super) fn keep_local_team_names(&self, games: &mut [GameSummary]) {
        let Some(hand) = self.awaiting.as_ref() else {
            return;
        };
        let Some(old) = self.games.iter().find(|g| g.id == hand.game_id && g.yours) else {
            return;
        };
        let Some(mut labels) = old.local_team_names.clone() else {
            return;
        };
        let Some(game) = games.iter_mut().find(|g| {
            g.id == old.id
                && g.yours
                && g.mine().is_some()
                && g.team_names.is_none()
                && !g.rematch
                && matches!(g.state.as_str(), "waiting" | "playing")
        }) else {
            return;
        };
        if old
            .seats
            .iter()
            .map(|s| s.team)
            .ne(game.seats.iter().map(|s| s.team))
        {
            labels.membership_changed(game.seats.iter().filter_map(|s| s.team));
        }
        game.local_team_names = Some(labels);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lobby::{GameListing, GameSeat, LobbyEvent, SeatHandover};

    fn game() -> GameSummary {
        GameSummary {
            id: "room".into(),
            yours: true,
            state: "waiting".into(),
            seats: vec![
                GameSeat {
                    taken: true,
                    you: true,
                    team: Some(1),
                    ..GameSeat::default()
                },
                GameSeat::default(),
            ],
            ..GameSummary::default()
        }
    }
    fn host(room: GameSummary) -> Lobby {
        let mut lobby = Lobby::default();
        lobby.apply(LobbyEvent::LoggedIn {
            token: "local".into(),
            username: None,
        });
        lobby.apply(LobbyEvent::Seated(SeatHandover {
            game_id: room.id.clone(),
            seat: 0,
            seat_token: "local".into(),
            local: false,
        }));
        lobby.apply(LobbyEvent::Games(GameListing::of(vec![room])));
        lobby.busy = false;
        lobby
    }
    fn edit() -> TeamNameCommand {
        TeamNameCommand {
            revision: 0,
            team: 1,
            name: "Ravens".into(),
        }
    }

    #[test]
    fn legacy_team_names_stay_local_to_the_host_and_never_override_server_names() {
        let mut lobby = host(game());
        assert_eq!(lobby.rename_team("room", false, edit()), Ok(None));
        lobby.apply(LobbyEvent::Games(GameListing::of(vec![game()])));
        assert_eq!(lobby.games()[0].team_name(1), Some("Ravens"));
        let json = serde_json::to_string(&lobby.games()[0]).unwrap();
        assert!(!json.contains("Ravens"));
        let mut online = game();
        online.team_names = Some(TeamNames::default());
        lobby.apply(LobbyEvent::Games(GameListing::of(vec![online])));
        assert_eq!(lobby.games()[0].team_name(1), None);
        assert!(lobby.rename_team("room", false, edit()).is_err());
    }

    #[test]
    fn shared_names_wait_for_the_acknowledgement_and_reject_a_wrong_room() {
        let mut online = game();
        online.team_names = Some(TeamNames::default());
        let mut lobby = host(online);
        assert_eq!(
            lobby.rename_team("other", true, edit()),
            Err(TeamNameFault::Changed)
        );
        assert!(matches!(
            lobby.rename_team("room", true, edit()),
            Ok(Some(LobbyRequest::RenameTeam { .. }))
        ));
        assert_eq!(lobby.games()[0].team_name(1), None);
    }
}
