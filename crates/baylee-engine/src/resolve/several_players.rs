//! Several players named by one requirement: "any number of target players",
//! "two target players" (CR 115.1, 601.2c).

use super::subjects::ActiveTargetGroup;
use super::{Resolution, chosen};
use crate::eval;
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
    let Some(object) = state.object(res.on_stack) else {
        return false;
    };
    let several = |req: &TargetReq| req.max > 1 || req.count_is_x || req.count_is_times_kicked;
    let group = res
        .subject
        .target_restore_frames
        .last()
        .map(|frame| frame.active_group);
    let req = match group {
        Some(ActiveTargetGroup::All) => return false,
        // The modes of a spell cast with several take the object's groups in
        // turn, and the resolution does not say whose this one is. The answer
        // is known where every requirement for several names players only.
        _ if object.modes.count_ones() > 1 => {
            let mut asked = [object.target_req(), object.second_target_req()]
                .into_iter()
                .chain(object.extra_target_instances().iter().map(|inst| inst.req))
                .flatten()
                .filter(several)
                .peekable();
            return asked.peek().is_some() && asked.all(|req| eval::names_only_players(&req.spec));
        }
        None => object.target_req(),
        Some(ActiveTargetGroup::Second) => object.second_target_req(),
        Some(ActiveTargetGroup::Third) => object.third_target_req(),
    };
    req.is_some_and(|req| several(&req) && eval::names_only_players(&req.spec))
}
