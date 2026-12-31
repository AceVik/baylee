//! A player whose client went away (`docs/protocol/seat-socket.md`
//! §"Leaving, and losing the connection").
//!
//! A waiting room has no engine to hold a chair, so the gateway does: when
//! an account's last socket closes ([`crate::presence`]) a departure is
//! armed, and if the account has opened none by the time it falls due it
//! stands up from every room it waits in, exactly as its own `Leave` would
//! (`LobbyGame::leave`): the room passes to whoever has been there longest
//! or closes, and the lobby feed tells everyone still looking. A client that
//! quits on purpose says so (`POST /lobby/depart`) and is not waited for.
//!
//! A running game is not this module's: its engine holds the chair
//! (`Deadline::StandIn`, the pause), and is told about a deliberate
//! departure by [`depart`].

use crate::{
    ErrorBody, HeaderMap, Json, Shared, State, StatusCode, auth, authed, chair, routes, v1,
};

/// How long a waiting room keeps the chair of a player whose client went
/// away without saying so, in seconds (`BAYLEE_ROOM_GRACE_SECS`).
///
/// A minute: long enough for a restart into an update, which walks back to
/// the room it left (`docs/client/restart.md` §"Restarting into an update"),
/// and for a dropped Wi-Fi; short enough that a room whose host closed the
/// lid is gone before anyone wonders why it never starts. The same number as
/// the minute a client restarting into an update has always been given.
pub(crate) const ROOM_GRACE_SECS: u32 = 60;

/// `account_id`'s socket closed: if it was the last, arm its departure.
pub(crate) fn socket_closed(state: &Shared, account_id: &str) {
    if state.presence.here(account_id) {
        return;
    }
    let visits = state.presence.visits(account_id);
    let state = state.clone();
    let account_id = account_id.to_owned();
    tokio::spawn(async move {
        tokio::time::sleep(state.settings.room_grace()).await;
        // Back in between, whether or not it has gone again since: the
        // later closing armed its own departure, and that one decides.
        if state.presence.here(&account_id) || state.presence.visits(&account_id) != visits {
            return;
        }
        let left = leave_waiting_rooms(&state, &account_id);
        if left > 0 {
            tracing::info!(
                rooms = left,
                "a player whose client went away left its rooms"
            );
        }
    });
}

/// Stands `account_id` up from every room still waiting; how many.
pub(crate) fn leave_waiting_rooms(state: &Shared, account_id: &str) -> usize {
    let left = state
        .lobby
        .lock()
        .leave_waiting_rooms(account_id, auth::now_secs());
    for id in &left {
        state.social.close_invites_of(id, account_id);
        chair::revoke(state, id, account_id);
    }
    if !left.is_empty() {
        state.lobby_moved();
        tokio::spawn(crate::lobby::warnings::catch_up(state.clone()));
    }
    left.len()
}

/// `POST /lobby/depart`: the client is quitting on purpose.
///
/// Every waiting room it sits in is left at once, and every running casual game
/// it still plays in is told the player left (`SeatDetached { left: true }`):
/// the house takes the chair now if another player is at the table, and the
/// game ends if none is. A crash says none of this and is waited for
/// instead. Answers `204` whether or not there was anything to leave.
///
/// @route POST /lobby/depart
/// @scope public
/// @summary Leave every table on purpose
/// @description What a client sends when its player leaves on purpose (never
/// when the application merely closes). The caller stands up from every
/// waiting room at once, and every casual game it still plays in is told the
/// player left: the house takes the chair if another player is at the
/// table, and the game ends if none is. `204` whether or not there was
/// anything to leave. Ranked games use their own game connection for departure,
/// and solo Tower runs stay paused for rejoin unless conceded inside the duel.
/// @tag Lobby
/// @security bearer
/// @insert `SessionRefusals`
/// @return 204: "Left, or there was nothing to leave"
pub(crate) async fn depart(
    State(state): State<Shared>,
    headers: HeaderMap,
) -> Result<StatusCode, (StatusCode, Json<ErrorBody>)> {
    let account_id = authed(&state, &headers).await?;
    leave_waiting_rooms(&state, &account_id);
    depart_running(&mut state.lobby.lock(), &account_id);
    Ok(StatusCode::NO_CONTENT)
}

/// Keep the departure, socket revocation and synchronous engine enqueue
/// under the same lock as attachment. A chair handed to the house cannot
/// retain an old viewer. Already eliminated players hold no chair to give
/// up, even if they are still watching when they leave another game.
fn depart_running(lobby: &mut crate::lobby::Lobby, account_id: &str) {
    for game in lobby.games.values_mut() {
        if game.state != crate::lobby::LobbyState::Playing
            || game.ranked.is_some()
            || game.is_tower()
        {
            continue;
        }
        let Some(link) = &game.engine else { continue };
        let Some(chair) = game.seats.iter_mut().find(|chair| {
            !chair.participation_ended && chair.account_id.as_deref() == Some(account_id)
        }) else {
            continue;
        };
        chair.socket_pending = None;
        chair.socket_owner = None;
        chair.socket_lost = Some(auth::now_secs());
        routes::to_engine(
            link,
            v1::envelope::Msg::SeatDetached(v1::SeatDetached {
                seat: chair.seat as u32,
                left: true,
            }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lobby::{Lobby, LobbyGame, LobbySeat, LobbyState};
    use baylee_protocol::execution::{Identity, Variant};

    fn running_game(
        id: &str,
        account: &str,
        tower: bool,
    ) -> (
        LobbyGame,
        tokio::sync::mpsc::UnboundedReceiver<v1::Envelope>,
    ) {
        let mut seat = LobbySeat::open(0);
        seat.account_id = Some(account.to_owned());
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let mut game = LobbyGame {
            state: LobbyState::Playing,
            seats: vec![seat, LobbySeat::open(1)],
            engine: Some(tx),
            ..LobbyGame::blank(id.to_owned(), 1)
        };
        if tower {
            game.execution = Some(Identity::native(
                Variant::Tower,
                baylee_build::short(),
                baylee_build::COMMIT,
                1,
            ));
        }
        (game, rx)
    }

    #[test]
    fn depart_skips_tower_games_while_detaching_casual_games() {
        let mut lobby = Lobby::default();
        let (casual, mut casual_rx) = running_game("casual-1", "acct-1", false);
        let (tower, mut tower_rx) = running_game("tower-1", "acct-1", true);
        lobby.games.insert("casual-1".into(), casual);
        lobby.games.insert("tower-1".into(), tower);

        depart_running(&mut lobby, "acct-1");
        assert!(matches!(
            casual_rx.try_recv().unwrap().msg,
            Some(v1::envelope::Msg::SeatDetached(v1::SeatDetached {
                seat: 0,
                left: true
            }))
        ));
        assert!(
            tower_rx.try_recv().is_err(),
            "Tower table must stay paused and never receive SeatDetached {{ left: true }}"
        );
    }

    #[test]
    fn leaving_one_game_cannot_give_an_eliminated_seat_to_the_house() {
        let mut lobby = Lobby::default();
        let owner = uuid::Uuid::now_v7();
        let pending = uuid::Uuid::now_v7();
        let (mut previous, mut previous_rx) = running_game("previous", "guest", false);
        previous.seats.push(LobbySeat::open(2));
        previous.seats[0].socket_owner = Some(owner);
        assert!(previous.end_participation(&[0]));
        let (mut next, mut next_rx) = running_game("next", "guest", false);
        next.seats[0].socket_pending = Some(pending);
        next.seats[0].socket_owner = Some(owner);
        lobby.games.insert("previous".into(), previous);
        lobby.games.insert("next".into(), next);

        depart_running(&mut lobby, "other");
        assert_eq!(lobby.games["next"].seats[0].socket_pending, Some(pending));
        assert_eq!(lobby.games["next"].seats[0].socket_owner, Some(owner));
        assert!(next_rx.try_recv().is_err());
        depart_running(&mut lobby, "guest");
        assert_eq!(lobby.games["previous"].seats[0].socket_owner, Some(owner));
        assert!(previous_rx.try_recv().is_err());
        assert!(lobby.games["next"].seats[0].socket_pending.is_none());
        assert!(lobby.games["next"].seats[0].socket_owner.is_none());
        assert!(next_rx.try_recv().is_ok());
    }
}
