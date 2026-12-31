//! Which networked games a staged update waits for, from what the lobby and
//! the table know (`docs/client/restart.md` §"Restarting into an update").
//!
//! A game counts from the moment its table opens, so that a client which is
//! killed there still finds it written down. It stops counting at its result,
//! or when the gateway no longer lists the seat, or Central the match. The
//! gateway is asked only while an update is ready, and is asked for the
//! account's own seats: the lobby's pages do not show every one of them.

use super::super::{LobbyState, Screen, http};
use crate::host::LinkState;
use crate::update::native::games::{Games, now};
use crate::update::{Shown, UpdateNotice};
use crate::{DuelPhase, InstalledHost};
use baylee_client_core::lobby::gateway_info::Probe;
use baylee_client_core::lobby::resume::Listing;
use baylee_client_core::updating::games::{RANKED, restart_keeps_a_networked_seat};
use bevy::prelude::*;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How often a gateway is asked again while one of its games holds an update.
const AGAIN: Duration = Duration::from_mins(1);

/// What a gateway answered: its address, and the games that still have a seat
/// of this account's.
type Told = Arc<Mutex<Option<(String, Vec<String>)>>>;

/// When a gateway was last asked which games this account has a seat at.
#[derive(Default)]
pub(super) struct Asked {
    /// The session it was asked in, until a table opens.
    session: Option<(u64, u64)>,
    at: Duration,
    told: Told,
}

/// Keeps the games a staged update waits for, and says on the notice whether
/// it waits.
pub(super) fn keep_the_games(
    games: Option<Res<Games>>,
    notice: Option<ResMut<UpdateNotice>>,
    state: Res<LobbyState>,
    phase: Option<Res<State<DuelPhase>>>,
    host: Option<Res<InstalledHost>>,
    time: Res<Time<Real>>,
    mut asked: Local<Asked>,
) {
    let (Some(games), Some(mut notice)) = (games, notice) else {
        return;
    };
    let ready = match &notice.shown {
        Some(Shown::Ready { version, .. }) => Some(version.clone()),
        _ => None,
    };
    let phase = phase.map_or(DuelPhase::Closed, |phase| *phase.get());
    let at_table = phase != DuelPhase::Closed;
    let here = at_table && sits_here(&games, &state, phase, host.as_deref());
    if at_table {
        asked.session = None;
    } else {
        if let Some(matches) = state.ranked_net.running() {
            games.change(|kept| kept.told(RANKED, &matches, now()));
        }
        ask(&mut asked, &state, ready.is_some(), &notice, time.elapsed());
    }
    let told = asked.told.lock().ok().and_then(|mut told| told.take());
    if let Some((gateway, running)) = told {
        games.change(|kept| kept.told(&gateway, &running, now()));
    }
    let keeps = |gateway: &str| {
        let info = match state.probes.get(gateway) {
            Some(Probe::Known(info)) => Some(info),
            _ => None,
        };
        ready.as_deref().is_some_and(|ready| {
            restart_keeps_a_networked_seat(ready, info, baylee_protocol::PROTOCOL_VERSION)
        })
    };
    let waits = here || games.hold(keeps);
    games.wait(waits);
    let shown = waits && ready.is_some();
    if notice.waits != shown {
        notice.waits = shown;
    }
}

/// Whether this client sits at a networked game that is not over, and writes
/// down which. Somebody who only watches has no seat to lose, and a LAN party
/// has none that a client started again could go back to.
fn sits_here(
    games: &Games,
    state: &LobbyState,
    phase: DuelPhase,
    host: Option<&InstalledHost>,
) -> bool {
    let Some(host) = host.map(|host| &host.0) else {
        return false;
    };
    let link = host.link();
    if link == LinkState::Local || host.watching() {
        return false;
    }
    let game = (!host.at_a_party()).then(|| own_game(state)).flatten();
    let refused = matches!(link, LinkState::Refused { .. });
    if let Some((gateway, game)) = game {
        games.change(|kept| match phase {
            DuelPhase::Opening | DuelPhase::Playing if refused => kept.refused(&gateway, &game),
            DuelPhase::Opening | DuelPhase::Playing => kept.sits(&gateway, &game, now()),
            DuelPhase::Finished => kept.over(&gateway, &game),
            DuelPhase::Closed => false,
        });
    }
    !refused && matches!(phase, DuelPhase::Opening | DuelPhase::Playing)
}

/// The networked game this client is at, and where it is played.
fn own_game(state: &LobbyState) -> Option<(String, String)> {
    if let Some(game) = state.ranked_net.at_the_table() {
        return Some((RANKED.to_owned(), game));
    }
    match state.lobby.screen() {
        Screen::Seated(seat) if !seat.local && !seat.watching() => {
            Some((state.gateway.clone(), seat.game_id.clone()))
        }
        _ => None,
    }
}

/// Asks the gateway which of its games this account still has a seat at: once
/// in a session, again after every table, and every minute while the update
/// waits.
fn ask(asked: &mut Asked, state: &LobbyState, ready: bool, notice: &UpdateNotice, now: Duration) {
    let session = (state.gateway_epoch, state.lobby.session_serial());
    let due =
        asked.session != Some(session) || (notice.waits && now.saturating_sub(asked.at) >= AGAIN);
    let Some(token) = state
        .lobby
        .token()
        .filter(|_| ready && due && !state.lobby.offline() && !state.gateway.is_empty())
    else {
        return;
    };
    asked.session = Some(session);
    asked.at = now;
    let gateway = state.gateway.clone();
    let url = format!("{}/lobby/seats", gateway.trim_end_matches('/'));
    let request = http::bearer(
        ehttp::Request::get(url).with_timeout(Some(http::PROBE_TIMEOUT)),
        Some(token),
    );
    let told = Arc::clone(&asked.told);
    crate::transport::fetch(request, move |answer| {
        let Some(listing) = answer
            .ok()
            .filter(|said| said.ok)
            .and_then(|said| Listing::parse(said.text()?))
        else {
            return;
        };
        let running = listing.seats.into_iter().filter(|seat| seat.playing);
        if let Ok(mut told) = told.lock() {
            *told = Some((gateway, running.map(|seat| seat.game_id).collect()));
        }
    });
}

#[cfg(test)]
#[path = "games_tests.rs"]
mod tests;
