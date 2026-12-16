//! Private Adventure games. Only the authenticated realm can request an
//! encounter. It sees outcomes, never a seat capability or a player's account.
//! A duplicate launch is a read, even after the gateway restarts.

mod scenario;
mod settlement;
#[cfg(test)]
mod tests;

use crate::lobby::{LobbyGame, LobbySeat};
use crate::{Shared, auth, engine, sessions};
use baylee_db::world_encounter::{self as store, PartyEnding};
use baylee_world_protocol::{
    Entrant, Event, GatewayIn, Outcome, PARTY_LIMIT, Reinforcement, Rival,
};
use std::time::Duration;
use tokio::sync::oneshot;
use tokio::time::timeout;
use uuid::Uuid;

pub(super) use settlement::reconcile;
pub(crate) use settlement::{Binding, ending};

const STORAGE_WAIT: Duration = Duration::from_secs(3);

pub(super) enum Foe {
    House(Vec<Reinforcement>),
    Duel([Rival; 2]),
}

fn reply(state: &Shared, encounter: Uuid, result: Outcome, ending: PartyEnding) {
    // On a dropped connection the realm asks again with the same ID.
    let delivered = state.world.send_realm(&GatewayIn::Outcome {
        encounter,
        result,
        final_life: ending.final_life,
        eliminated: ending.eliminated,
    });
    tracing::debug!(%encounter, ?result, delivered, "world encounter status");
}

pub(super) async fn launch(state: Shared, encounter: Uuid, players: Vec<Entrant>, foe: Foe) {
    // Store both boundaries even if the table disappears before recovery.
    let (party, enemies) = match &foe {
        Foe::House(foes)
            if (1..=PARTY_LIMIT).contains(&players.len())
                && (1..=PARTY_LIMIT).contains(&foes.len()) =>
        {
            (players.len() as u8, foes.len() as u8)
        }
        Foe::Duel(_) if players.len() == 2 => (1, 1),
        _ => return reply(&state, encounter, Outcome::Aborted, PartyEnding::default()),
    };
    if encounter.get_version_num() != 7 || encounter.get_variant() != uuid::Variant::RFC4122 {
        return reply(&state, encounter, Outcome::Aborted, PartyEnding::default());
    }
    // No engine can be ordered until the unique reservation is durable. A
    // timeout leaves the reservation uncertain, so ask the realm to recheck.
    let game = match timeout(
        STORAGE_WAIT,
        store::reserve(&state.db, encounter, party, enemies),
    )
    .await
    {
        Ok(Ok(Some(game))) => game.to_string(),
        Ok(Ok(None)) => return reconcile(state, encounter).await,
        _ => {
            tracing::warn!(%encounter, "world encounter reservation unavailable");
            return reply(&state, encounter, Outcome::Active, PartyEnding::default());
        }
    };
    match start(&state, encounter, &game, party, &players, foe) {
        Ok(finished) => {
            tracing::info!(%encounter, game_id = game, party, enemies, humans=players.len(), "world encounter started");
            reply(&state, encounter, Outcome::Active, PartyEnding::default());
            // One wake-up per live game, no polling task and no reference
            // cycle keeping the gateway alive during shutdown.
            let state = std::sync::Arc::downgrade(&state);
            tokio::spawn(async move {
                if finished.await.is_ok()
                    && let Some(state) = state.upgrade()
                {
                    reconcile(state, encounter).await;
                }
            });
        }
        Err(reason) => {
            tracing::warn!(%encounter, game_id = game, reason, "world encounter refused");
            reply(&state, encounter, Outcome::Aborted, PartyEnding::default());
        }
    }
}

/// Bind player credentials after the last database await. No realm-provided
/// account ID or claimed display name participates in this decision.
fn bind(
    hub: &super::Hub,
    sessions: &sessions::Book,
    limiter: &auth::RateLimiter,
    game: &str,
    seats: &mut [LobbySeat],
    players: &[Entrant],
    foe: &Foe,
) -> Result<Vec<(Uuid, Event)>, &'static str> {
    let mut tickets = Vec::with_capacity(players.len());
    let mut accounts = std::collections::BTreeSet::new();
    for (seat, player) in seats.iter_mut().zip(players) {
        let (account, key) = hub.player(player.session).ok_or("world player left")?;
        let live = sessions
            .get(&key, sessions::now())
            .ok_or("expired session")?;
        if live.account() != account
            || live
                .signed()
                .is_some_and(|s| s.admin || s.ranked_match.is_some())
            || !accounts.insert(account.clone())
        {
            return Err("invalid or duplicate world player");
        }
        if !limiter.allow(&account) {
            return Err("too many game starts");
        }
        let (rival, reinforcements) = match foe {
            Foe::House(foes) => {
                let (primary, rest) = foes.split_first().ok_or("missing world opponent")?;
                (
                    &primary.rival,
                    rest.iter().map(|other| other.rival.clone()).collect(),
                )
            }
            Foe::Duel([host, guest]) => match seat.seat {
                0 => (guest, Vec::new()),
                1 => (host, Vec::new()),
                _ => return Err("invalid world opponent"),
            },
        };
        let token = auth::new_token();
        seat.account_id = Some(account);
        seat.central_session = Some(key);
        seat.seat_token_hash = Some(auth::token_hash(&token));
        tickets.push((
            player.session,
            Event::Seat {
                game: game.to_owned(),
                rival: rival.clone(),
                reinforcements,
                token,
                seat: u8::try_from(seat.seat).map_err(|_| "invalid seat")?,
            },
        ));
    }
    Ok(tickets)
}

fn start(
    state: &Shared,
    encounter: Uuid,
    id: &str,
    party: u8,
    players: &[Entrant],
    foe: Foe,
) -> Result<oneshot::Receiver<()>, &'static str> {
    let seed = auth::new_game_seed();
    let (preset, mut seats) = match &foe {
        Foe::House(foes) => {
            scenario::table(players, foes, seed, state.reconnect_secs, &state.blocks)
        }
        Foe::Duel(_) => scenario::practice(players, seed, state.reconnect_secs, &state.blocks),
    }?;
    let tickets = bind(
        &state.world,
        &state.sessions,
        &state.game_limiter,
        id,
        &mut seats,
        players,
        &foe,
    )?;
    let rules = preset.house_rules.clone();
    let prints = crate::table_prints(&preset);
    let (binding, finished) = Binding::new(
        encounter,
        party,
        match foe {
            Foe::House(foes) => foes.into_iter().map(|other| other.rival).collect(),
            Foe::Duel(_) => Vec::new(),
        },
    );
    let mut game = LobbyGame::playing(id.to_owned(), seats, preset, auth::now_secs());
    game.world = Some(binding);
    game.allow_spectators = false;
    game.house_rules = rules;
    {
        let mut lobby = state.lobby.lock();
        if lobby.games.contains_key(id) {
            return Err("duplicate game ID");
        }
        for seat in game.seats.iter().take(players.len()) {
            let account = seat.account_id.as_deref().ok_or("unbound seat")?;
            crate::routes::participation::account(&lobby, account, None)
                .map_err(|_| "player already at a table")?;
        }
        lobby.games.insert(id.to_owned(), game);
    }
    if let Err(reason) = engine::start_engine(state, id) {
        engine::end_game(state, id);
        return Err(reason);
    }
    state.art.warm(prints);
    state.lobby_moved();
    for (session, ticket) in tickets {
        if !state.world.send_player(session, &ticket) {
            // Only the owning account may reclaim its seat. The engine's
            // normal connection deadline also applies to an undelivered seat.
            tracing::warn!(game_id = id, "world player left before seat delivery");
        }
    }
    Ok(finished)
}
