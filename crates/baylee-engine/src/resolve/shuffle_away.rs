//! Hands, graveyards and permanents shuffled away together
//! (`Effect::ShuffleAllIntoLibrary`).

use super::{Pending, Resolution, answers, chosen, players_of};
use crate::event::Cause;
use crate::object::ObjectKind;
use crate::state::GameState;
use crate::zone::{Zone, ZoneLocation, ZonePosition};
use baylee_cards_dsl::PlayerRel;
use baylee_core::ids::{ObjectId, PlayerId};

pub(super) fn start(
    state: &mut GameState,
    res: &mut Resolution,
    who: PlayerRel,
    graveyard: bool,
    then_draw: bool,
) -> Option<Pending> {
    let mut players = players_of(who, state, res.controller, res);
    chosen::order_apnap(state, &mut players);
    let moves: Vec<(ObjectId, ZoneLocation)> = players
        .iter()
        .flat_map(|&player| {
            objects_of(state, player, graveyard)
                .into_iter()
                .map(move |object| (object, ZoneLocation::Library(player)))
        })
        .collect();
    // CR 903.9b, before anything moves: the last answer re-enters here.
    if let Some(question) = answers::ask_commander_replace(state, res, &moves) {
        return Some(question);
    }
    let mut shuffled = vec![0_usize; players.len()];
    for (object, to) in moves {
        if let Some(moving) = state.object_mut(object) {
            moving.kind = ObjectKind::Card;
        }
        let moved = state.move_object(object, to, ZonePosition::Top, Cause::Effect);
        // A token went there as well, and ceases to exist only later
        // (CR 111.7); a commander kept out of the library did not.
        let arrived = moved.is_ok()
            && state
                .object(object)
                .is_none_or(|object| object.zone == Zone::Library);
        if !arrived {
            continue;
        }
        if let ZoneLocation::Library(owner) = to
            && let Some(at) = players.iter().position(|player| *player == owner)
        {
            shuffled[at] += 1;
        }
        // Nobody can draw it, though: only cards are left in the library by
        // the time anybody draws, and the next state-based actions find the
        // token by its own record.
        if state
            .object(object)
            .is_some_and(|object| object.card.is_none())
        {
            state.zones.remove(object, to);
        }
    }
    // A library is shuffled although nothing went there (CR 701.24d).
    for &player in &players {
        state.shuffle_library(player);
    }
    if then_draw {
        for (player, n) in players.into_iter().zip(shuffled) {
            state.draw_cards(player, n);
        }
    }
    None
}

/// All cards in the player's hand, all permanents they own, and their
/// graveyard when it goes too. A phased-out permanent is treated as though it
/// didn't exist (CR 702.26b).
fn objects_of(state: &GameState, player: PlayerId, graveyard: bool) -> Vec<ObjectId> {
    let mut objects = state.zones.list(ZoneLocation::Hand(player)).clone();
    if graveyard {
        objects.extend(state.zones.list(ZoneLocation::Graveyard(player)));
    }
    objects.extend(state.battlefield_seen().filter(|&id| {
        state
            .object(id)
            .is_some_and(|object| object.owner == player)
    }));
    objects
}
