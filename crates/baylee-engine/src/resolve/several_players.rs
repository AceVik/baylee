//! Several players named by one requirement: "any number of target players",
//! "two target players" (CR 115.1, 601.2c).

use super::subjects::ActiveTargetGroup;
use super::{Resolution, chosen};
use crate::eval;
use crate::event::Cause;
use crate::state::GameState;
use baylee_cards_dsl::TargetReq;
use baylee_core::ids::PlayerId;

/// The players [`PlayerRel::Chosen`](baylee_cards_dsl::PlayerRel::Chosen)
/// means where one requirement named more than one of them, in turn order
/// (CR 101.4): each of them does what the instruction says.
///
/// Empty for every other group of two or more. Players named by two
/// requirements ("target player … another target player") are two different
/// people to the text, and so are the ones an "any target" requirement named
/// beside its objects: an instruction that says "that player" of those has
/// no single answer.
pub(super) fn targeted(state: &GameState, res: &Resolution) -> Vec<PlayerId> {
    if res.target_players.len() < 2 || !asked_for(state, res) {
        return Vec::new();
    }
    let mut players = res.target_players.iter().collect();
    chosen::order_apnap(state, &mut players);
    players
}

/// Whether the targets being acted on were asked for by a requirement that
/// names players only and more than one of them, however many were named.
pub(super) fn asked_for(state: &GameState, res: &Resolution) -> bool {
    group_req(state, res).is_some_and(|req| eval::names_only_players(&req.spec))
}

/// Whether the targets being acted on are one group that may hold several,
/// however many are left of it: what stands in the second group then belongs
/// to another mode.
pub(super) fn one_group(state: &GameState, res: &Resolution) -> bool {
    group_req(state, res).is_some()
}

/// The requirement behind the targets being acted on, where it may name more
/// than one.
fn group_req(state: &GameState, res: &Resolution) -> Option<TargetReq> {
    let object = state.object(res.on_stack)?;
    let several = |req: &TargetReq| req.max > 1 || req.count_is_x || req.count_is_times_kicked;
    let group = res
        .subject
        .target_restore_frames
        .last()
        .map(|frame| frame.active_group);
    let [first, second, third] = res.subject.asked().map_or_else(
        || {
            [
                object.target_req(),
                object.second_target_req(),
                object.third_target_req(),
            ]
        },
        |asked| asked.0,
    );
    let req = match group {
        Some(ActiveTargetGroup::All) => return None,
        None => first,
        Some(ActiveTargetGroup::Second) => second,
        Some(ActiveTargetGroup::Third) => third,
    };
    req.filter(several)
}

/// Two players exchange life totals (CR 701.12c): both changes happen, or
/// neither does where a player's life can't make its own (CR 701.12a).
pub(super) fn exchange_life_totals(state: &mut GameState, one: PlayerId, other: PlayerId) {
    // CR 810.9e: teammates cannot exchange a shared life total.
    if other == one || state.other_head(one) == Some(other) {
        return;
    }
    let mine = state.players[usize::from(one.get())].life;
    let theirs = state.players[usize::from(other.get())].life;
    let can = |player: PlayerId, delta: i32| {
        delta == 0
            || (!state.life_total_cant_change(player)
                && (delta >= 0 || !state.cant_lose_life(player))
                && (delta <= 0 || !state.cant_gain_life(player)))
    };
    if can(one, theirs - mine) && can(other, mine - theirs) {
        state.change_life(one, theirs - mine, Cause::Effect);
        state.change_life(other, mine - theirs, Cause::Effect);
    }
}
