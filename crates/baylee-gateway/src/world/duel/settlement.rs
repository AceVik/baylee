//! Both the live notification and restart recovery use the same evidence.
//! Only the game's authenticated engine socket can write that evidence.

use super::{STORAGE_WAIT, reply, store};
use crate::Shared;
use crate::lobby::{LobbyGame, LobbyState};
use baylee_world_protocol::{Outcome, PARTY_LIMIT};
use tokio::sync::oneshot;
use tokio::time::timeout;
use uuid::Uuid;

pub(crate) struct Binding {
    party: u8,
    rival: Option<baylee_world_protocol::Rival>,
    done: Option<oneshot::Sender<()>>,
}

impl Binding {
    pub(super) fn new(
        party: u8,
        rival: Option<baylee_world_protocol::Rival>,
    ) -> (Self, oneshot::Receiver<()>) {
        let (done, finished) = oneshot::channel();
        (
            Self {
                party,
                rival,
                done: Some(done),
            },
            finished,
        )
    }

    // The host carries the public English fallback even when recovering a
    // seat via the ordinary lobby, without a new localized Adventure ticket.
    pub(crate) fn opponent(&self, seat: usize) -> Option<String> {
        let rival = self.rival.as_ref()?;
        let party = usize::from(self.party);
        (party..2 * party)
            .contains(&seat)
            .then(|| rival.label(false, seat - party))
    }

    pub(crate) fn notify(&mut self) {
        if let Some(done) = self.done.take() {
            let _ = done.send(());
        }
    }
}

/// The engine lists every member of the winning team, including eliminated
/// teammates, in ascending seat order. Compare before any narrowing conversion.
pub(super) fn outcome<T: Copy + Into<i64>>(party: i16, winners: &[T]) -> Outcome {
    if !(1..=PARTY_LIMIT).contains(&usize::try_from(party).unwrap_or_default()) {
        return Outcome::Aborted;
    }
    let party = i64::from(party);
    let seats = winners.iter().copied().map(Into::into);
    if winners.is_empty() {
        Outcome::Draw
    } else if seats.clone().eq(0..party) {
        Outcome::Victory
    } else if seats.eq(party..2 * party) {
        Outcome::Defeat
    } else {
        Outcome::Aborted
    }
}

/// Called only on an authenticated `GameEnded` for this game. Mark the writer
/// pending under the same lock as the liveness check, before a concurrent
/// closure can see the table as finished. None denotes a non-world table.
pub(crate) fn ending(
    game: &mut LobbyGame,
    winners: &[u32],
    final_life: &[i32],
    eliminated: &[bool],
    complete: bool,
) -> Option<bool> {
    let binding = game.world.as_ref()?;
    game.record_finalizing = true;
    // Both vectors must cover both teams. Never let a mismatched or
    // older engine silently score a new encounter as a legacy result.
    let seats = 2 * usize::from(binding.party);
    if game.state != LobbyState::Playing
        || !complete
        || final_life.len() != seats
        || eliminated.len() != seats
    {
        return Some(false);
    }
    Some(match outcome(i16::from(binding.party), winners) {
        // The engine releases every human chair if only stand-ins remain.
        // A table the house finished against itself cannot earn a prize.
        Outcome::Victory if binding.rival.is_none() => true,
        Outcome::Victory => game
            .seats
            .iter()
            .take(usize::from(binding.party))
            .any(|seat| seat.account_id.is_some() && !seat.participation_ended),
        Outcome::Draw | Outcome::Defeat => true,
        Outcome::Active | Outcome::Aborted => false,
    })
}

async fn status(
    state: &Shared,
    encounter: Uuid,
) -> Result<(Outcome, store::PartyEnding), sea_orm::DbErr> {
    let Some(game) = store::game(&state.db, encounter).await? else {
        return Ok((Outcome::Aborted, store::PartyEnding::default()));
    };
    if state
        .lobby
        .lock()
        .games
        .get(&game.to_string())
        .is_some_and(|game| game.state == LobbyState::Playing || game.record_finalizing)
    {
        return Ok((Outcome::Active, store::PartyEnding::default()));
    }
    // Read after observing an idle writer, never before. A quit, cut stream,
    // technical closure (turn zero), or absent record cannot yield a prize.
    let Some(verdict) = store::finished(&state.db, encounter).await? else {
        return Ok((Outcome::Aborted, store::PartyEnding::default()));
    };
    let result = outcome(verdict.party, &verdict.winners);
    if result == Outcome::Aborted {
        return Ok((result, store::PartyEnding::default()));
    }
    Ok((result, verdict.ending))
}

pub(in crate::world) async fn reconcile(state: Shared, encounter: Uuid) {
    let (result, ending) =
        if let Ok(Ok(outcome)) = timeout(STORAGE_WAIT, status(&state, encounter)).await {
            outcome
        } else {
            // A storage fault is inconclusive, and the realm will retry.
            tracing::warn!(%encounter, "world encounter record unavailable");
            (Outcome::Active, store::PartyEnding::default())
        };
    reply(&state, encounter, result, ending);
}
