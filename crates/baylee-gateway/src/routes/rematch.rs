//! Playing the same table again.

use crate::{
    ErrorBody, HeaderMap, Json, LobbyGame, LobbyState, Path, Shared, State, StatusCode, auth,
    authed, db_down, err, lobby::pool::Pooled, routes::SeatGrant, store, try_start,
};

/// Plays the same table again — or joins the room somebody already opened.
///
/// A rematch is not a new room the players have to find each other in a
/// second time. The first press builds one with the whole arrangement copied
/// — the chairs, the sides they play for, who was in them, which ones were
/// the AI and how hard, the name and the password — and every press after
/// that joins *that* room. Which is what the route being idempotent buys:
/// two people pressing at the same moment sit down at one table, not two.
///
/// Pressing it is also the ready statement. `said_ready` means "I want to
/// play", and there is nothing else a button that says *play again* could be
/// saying — a caller seated un-ready would be left on the waiting veil for a
/// game nobody had told the gateway to start.
///
/// So the room starts itself once every chair is ready. That is not the rule
/// taken out of `set_seat`: that one fired when a player picked a deck to
/// look at it, and this one fires when everyone at the table has asked for
/// another game. An AI chair is ready as soon as it is configured, so a solo
/// player is one press from the next game, which is the case that matters
/// most — the game they are asking to repeat was itself one tap.
///
/// @route POST /lobby/games/{id}/rematch
/// @scope public
/// @summary Play the same table again
/// @description `{id}` is either the finished game or the room opened from
/// it. The first press opens a room with the table's arrangement copied
/// (chairs, sides, who sat where, the AI and its difficulty, the name, the
/// password, the clock) and each player's deck as it is saved now; every
/// press after that joins the same room. Pressing is also saying ready, and
/// the room starts itself once every chair is ready. Answers the caller's
/// chair in the new room.
/// @tag Lobby
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param id: String "The finished game's id, or its rematch room's"
/// @return 400: `$ErrorBody` "The room would start, but a deck at it does not load or a starting card does not resolve"
/// @return 403: `$ErrorBody` "The account is banned (`ban`) or must accept the terms first (`terms_required`), the caller did not sit at that table (`you were not at that table`), or its host removed them from the new room"
/// @return 404: `$ErrorBody` "No such game"
/// @return 409: `$ErrorBody` "The game is not over yet, it was a draft match, the rematch has already started, the caller is still playing another running game, or (the room starting) every chair is on one team or a deck holds a card blocked here"
/// @return 429: `$ErrorBody` "More than 30 rematches or starts by this account in a minute"
/// @return 500: `$ErrorBody` "The room would start, but the house deck is missing from this build"
/// @return 503: `$ErrorBody` "The account store, Baylee Central or the gateway's database is unavailable, or no engine could be ordered for a room that would start"
pub(crate) async fn rematch(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<SeatGrant>, (StatusCode, Json<ErrorBody>)> {
    let account_id = authed(&state, &headers).await?;
    let central_session = crate::central::seat_binding(&state, &headers)?;
    // Every deck of the table is read again before it is known whether the
    // room is open already.
    if !state.chair_limiter.allow(&format!("rematch:{account_id}")) {
        return Err(err(StatusCode::TOO_MANY_REQUESTS, "too many attempts"));
    }
    let seat_token = auth::new_token();
    // Lobby, then store, then lobby again — never both at once, which is the
    // rule `seat_names` states and every path here keeps. Nothing in this
    // crate nests the two, so there is no order to nest them in, and the one
    // that wanted both is this: a rematch plays each deck as it stands *now*,
    // so the chairs' deck ids are read out of the finished table before the
    // store is asked what those decks say today. `None` where the caller
    // addressed the room instead: it exists already, and nothing about it is
    // being built from a deck.
    let (played, terms) = {
        let lobby = state.lobby.lock();
        let game = lobby
            .games
            .get(&id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
        super::game_types::admit(&headers, game)?;
        may_rematch(game, &account_id)?;
        // Who sat there, not who knows the id: a game's id was in every
        // player's own listing while the table was waiting, so it is no
        // secret and cannot be what the check rests on.
        let played: Option<Vec<String>> = match game.state {
            // A rematch consents to the shared list everyone saw. An edit
            // in the host's collection cannot silently replace it.
            LobbyState::Over if game.setup.modes.same_deck => Some(Vec::new()),
            LobbyState::Over => Some(
                game.seats
                    .iter()
                    .flat_map(|s| s.deck.iter().chain(s.pool.iter().map(|one| &*one.deck)))
                    .filter(|d| d.kind != super::SUBMITTED)
                    .map(|d| d.id.clone())
                    .collect(),
            ),
            // The room itself. Both ends address the same rematch, because
            // the two people asking are looking at different things: the one
            // who just finished has the game's id on the screen in front of
            // them, and the one who went back to the lobby has the room's.
            LobbyState::Waiting if game.parent.is_some() => None,
            _ => return Err(err(StatusCode::CONFLICT, "that game is not over yet")),
        };
        (played, game.terms())
    };
    // One query for the whole table's decks rather than one per chair.
    let known = store::decks_by_id(&state.db, played.iter().flatten().cloned())
        .await
        .map_err(|e| db_down(&e))?;
    // Read and judged here and not under the lobby's lock; one that no longer
    // reads goes along as it is, and the start says so.
    let facts = state.pool_table().await;
    let known = known
        .into_iter()
        .map(|(id, deck)| match super::loaded_deck(&deck) {
            Ok(cards) => {
                let deck = Pooled::read(deck, cards);
                deck.judge(&terms, facts.as_ref());
                (id, deck)
            }
            Err(_) => (id, deck.into()),
        })
        .collect();
    let (room_id, seat) = {
        let mut lobby = state.lobby.lock();
        super::participation::account(&lobby, &account_id, None)?;
        // `played` is `None` when the caller addressed the rematch room
        // itself, which is then the room and there is nothing to open.
        let room_id = if played.is_none() {
            id.clone()
        } else {
            let opened = lobby
                .games
                .get(&id)
                .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?
                .rematch
                .clone();
            // A pointer whose room has been reaped is the same situation as
            // no pointer at all. Asked again here rather than above, because
            // two players pressing at once must not each open one.
            if let Some(open) = opened.filter(|open| lobby.games.contains_key(open)) {
                open
            } else {
                let room_id = auth::new_id();
                let mut room = {
                    let over = lobby
                        .games
                        .get(&id)
                        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
                    LobbyGame::rematch_of(over, room_id.clone(), auth::now_secs())
                };
                // A deck deleted in between leaves its chair the copy the
                // table played.
                room.refresh_decks(&known);
                lobby.games.insert(room_id.clone(), room);
                if let Some(over) = lobby.games.get_mut(&id) {
                    over.rematch = Some(room_id.clone());
                }
                room_id
            }
        };
        let room = lobby
            .games
            .get_mut(&room_id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
        if room.state != LobbyState::Waiting {
            return Err(err(StatusCode::CONFLICT, "the rematch has already started"));
        }
        let stranger = not_there(room, &account_id);
        let chair = room
            .seats
            .iter_mut()
            .find(|s| s.account_id.as_ref() == Some(&account_id))
            .ok_or(stranger)?;
        chair.seat_token_hash = Some(auth::token_hash(&seat_token));
        chair.central_session = central_session;
        chair.said_ready = true;
        let seat = chair.seat;
        room.review_decks(facts.as_ref(), Some(seat));
        (room_id, seat)
    };
    // Outside both locks, for the reason `start_room` gives: ordering an
    // engine must not happen underneath the lobby lock. A room that is not
    // ready yet stays waiting and the ticket is still good — whoever presses
    // last is the one who starts it.
    try_start(&state, &room_id, &account_id).await?;
    state.lobby_moved();
    Ok(Json(SeatGrant::ordinary(room_id, seat, seat_token)))
}

/// What `account` is told when it has no chair at `game`.
fn not_there(game: &LobbyGame, account: &str) -> (StatusCode, Json<ErrorBody>) {
    let why = if game.removals.of(account).is_some() {
        "the host removed you from this table"
    } else {
        "you were not at that table"
    };
    err(StatusCode::FORBIDDEN, why)
}

pub(super) fn may_rematch(
    game: &LobbyGame,
    account: &str,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    if !game
        .seats
        .iter()
        .any(|seat| seat.account_id.as_deref() == Some(account))
    {
        return Err(not_there(game, account));
    }
    if game.world.is_some() {
        return Err(err(
            StatusCode::CONFLICT,
            "return to Adventure to play again",
        ));
    }
    if game.ranked.is_some() {
        return Err(err(
            StatusCode::CONFLICT,
            "join the ranked queue to play again",
        ));
    }
    if game.challenge.is_some() {
        return Err(err(
            StatusCode::CONFLICT,
            "start challenge retries through Central",
        ));
    }
    if game
        .execution
        .as_ref()
        .is_some_and(|identity| identity.variant == baylee_protocol::execution::Variant::Tower)
    {
        return Err(err(
            StatusCode::CONFLICT,
            "continue Tower runs through the Tower service",
        ));
    }
    // A draft match plays the decks its pod holds, which no saved deck stands
    // for: its rematch would seat both players with nothing to play. The
    // pod's next round is the way on. Behind the Tower, whose climber has no deck
    // on the chair either.
    if game.state == LobbyState::Over
        && !game.setup.modes.same_deck
        && game.seats.iter().any(crate::lobby::LobbySeat::drafted)
    {
        return Err(err(
            StatusCode::CONFLICT,
            "return to the draft for its next round",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tower_private_opponent_build_cannot_be_copied_into_an_ordinary_rematch() {
        use baylee_core::{
            card_metadata::RulesMetadata,
            preset::{AIProfile, FormatId, GamePreset, HouseRules},
        };
        use baylee_protocol::execution::{Identity, Variant};
        let preset = GamePreset {
            format: FormatId::Custom,
            seed: 0,
            house_rules: HouseRules::default(),
            seats: Vec::new(),
            prints: Vec::new(),
            modifiers: Vec::new(),
            rules: RulesMetadata::default(),
        };
        let mut chair = crate::lobby::LobbySeat::open(0);
        chair.account_id = Some("owner".into());
        let mut game = LobbyGame::playing("synthetic".into(), vec![chair], preset, 0);
        assert!(may_rematch(&game, "owner").is_ok());
        assert!(may_rematch(&game, "foreign").is_err());
        game.execution = Some(Identity::native(
            Variant::Tower,
            baylee_build::short(),
            baylee_build::COMMIT,
            u32::from(AIProfile::GENERATION),
        ));
        // While it is played and once it is over: a climber's chair names no
        // deck, and neither does a drafter's.
        for state in [LobbyState::Playing, LobbyState::Over] {
            game.state = state;
            let (status, body) = may_rematch(&game, "owner").expect_err("a Tower game");
            assert_eq!(status, StatusCode::CONFLICT);
            assert!(body.error.contains("Tower"), "{}", body.error);
        }
    }

    #[test]
    fn a_rematch_is_for_who_sat_there_and_never_for_a_challenge() {
        let mut game = LobbyGame::blank("g".into(), 0);
        game.seats = vec![crate::lobby::LobbySeat::open(0)];
        let status = |game: &LobbyGame, account: &str| {
            may_rematch(game, account).err().map(|(status, _)| status)
        };
        assert_eq!(status(&game, ""), Some(StatusCode::FORBIDDEN));
        game.seats[0].account_id = Some("owner".into());
        assert_eq!(status(&game, "owner"), None);
        game.challenge = Some([1; 16]);
        assert_eq!(status(&game, "owner"), Some(StatusCode::CONFLICT));
        // A stranger learns only that it was not there, whatever the game.
        assert_eq!(status(&game, "foreign"), Some(StatusCode::FORBIDDEN));
    }
}
