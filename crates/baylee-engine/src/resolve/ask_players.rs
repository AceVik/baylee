//! "Each player may …": the players named decide one after another in turn
//! order and only then does anything happen ([`Effect::AskPlayers`],
//! CR 101.4). The answers stay inside the resolution until then: the players
//! asked later may know them, and nothing the views carry can say it yet.
//!
//! [`Effect::AskPlayers`]: baylee_cards_dsl::Effect::AskPlayers

use baylee_cards_dsl::{AskNeeds, PlayerRel};
use baylee_core::ids::{ObjectId, PlayerId};

use super::{
    AwaitingOp, Flow, Resolution, look_question, players_of, resolving_ability, run, search,
};
use crate::choice::{ArrangePlace, Pending, YesNoPrompt};
use crate::state::GameState;
use crate::zone::ZoneLocation;

/// Asks the first of `players` who could do it.
pub(super) fn start(
    state: &GameState,
    res: &mut Resolution,
    players: PlayerRel,
    needs: AskNeeds,
) -> Option<Pending> {
    let mut left = players_of(players, state, res.controller, res);
    left.retain(|&p| match needs {
        AskNeeds::Nothing => true,
        AskNeeds::CardsInHand(n) => state.zones.list(ZoneLocation::Hand(p)).len() >= usize::from(n),
        AskNeeds::Search => search::allowed(state, res, p, p),
        AskNeeds::Draw => {
            let drawn = state.per_turn.draws.get(usize::from(p.get()));
            state
                .draw_limit(p)
                .is_none_or(|limit| drawn.copied().unwrap_or(0) < limit)
        }
    });
    left.sort_by_key(|&p| crate::battle::sba::apnap_distance(state, p));
    left.reverse();
    next(state, res, left)
}

/// Asks the last of `left`, which is kept in reverse turn order.
fn next(state: &GameState, res: &mut Resolution, mut left: Vec<PlayerId>) -> Option<Pending> {
    let asked = loop {
        let player = left.pop()?;
        if !state.has_left(player) {
            break player;
        }
    };
    res.awaiting = Some(AwaitingOp::AskPlayers { asked, left });
    Some(Pending::YesNo {
        player: asked,
        prompt: YesNoPrompt::MayDo,
        source: resolving_ability(state, res),
    })
}

/// Records one answer and asks the next player, or goes on with the
/// resolution once everybody has answered.
pub(super) fn resume(state: &mut GameState, res: &mut Resolution, answer: bool) -> Option<Flow> {
    if !matches!(res.awaiting, Some(AwaitingOp::AskPlayers { .. })) {
        return None;
    }
    let Some(AwaitingOp::AskPlayers { asked, left }) = res.awaiting.take() else {
        unreachable!("just matched")
    };
    if answer {
        res.subject.note_captured_players(&[asked]);
    }
    if let Some(pending) = next(state, res, left) {
        return Some(Flow::Wait(pending));
    }
    res.pc += 1;
    Some(run(state, res))
}

/// `player` scries `raw` cards of their own library.
pub(super) fn scry(
    state: &mut GameState,
    res: &mut Resolution,
    player: PlayerId,
    raw: u32,
) -> Option<Pending> {
    // CR 701.22b: scry 0 is not a scry event.
    if raw == 0 {
        return None;
    }
    let raw = state.scries_instead(player, raw)?;
    let count = u8::try_from(raw).unwrap_or(u8::MAX);
    let looked: Vec<ObjectId> = state
        .zones
        .list(ZoneLocation::Library(player))
        .iter()
        .rev()
        .take(raw as usize)
        .copied()
        .collect();
    if looked.is_empty() {
        // CR 701.22d: scry triggers fire after the process completes,
        // even if looking/reordering was impossible on an empty library.
        state.record_scry_of_nothing(player, count);
        return None;
    }
    // COMPAT(rules_revision 6): below it the event carried the number asked
    // for, where a card says "the number of cards looked at".
    let count = if state.rules_revision < 6 {
        count
    } else {
        u8::try_from(looked.len()).unwrap_or(u8::MAX)
    };
    res.awaiting = Some(AwaitingOp::Scry {
        player,
        scried_count: Some(count),
    });
    Some(look_question(player, looked, ArrangePlace::LibraryBottom))
}
