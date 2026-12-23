//! "If you would lose the game, instead …" as a static ability
//! ([`Modifier::InsteadOfLosing`]; CR 614.1a, 104.3).

use baylee_cards_dsl::{LossInstead, Modifier};
use baylee_core::ids::{ObjectId, PlayerId};

use crate::event::Cause;
use crate::state::GameState;
use crate::zone::{ZoneLocation, ZonePosition};

/// Replaces `player`'s loss with the oldest such ability in force, and says
/// whether there was one. What is still wrong with the player afterwards
/// (ten poison counters) is asked again by the next check.
pub(super) fn replace(state: &mut GameState, player: PlayerId) -> bool {
    let found = state.effects.iter().find_map(|fx| {
        let Modifier::InsteadOfLosing(instead) = fx.modifier else {
            return None;
        };
        let source = fx.source?;
        (state.turn_member(fx.controller, player)
            && applies(state, player, fx.controller, source, instead))
        .then_some((source, fx.controller, instead))
    });
    let Some((source, controller, instead)) = found else {
        return false;
    };
    for head in state.heads(player) {
        if let Some(player) = state.players.get_mut(usize::from(head.get())) {
            player.tried_empty_draw = false;
        }
    }
    let life = match instead {
        LossInstead::ExileSource { life } => {
            if let Some(owner) = state.object(source).map(|object| object.owner) {
                put(state, source, ZoneLocation::Exile(owner));
            }
            life.unwrap_or(state.players[usize::from(controller.get())].starting_life)
        }
        LossInstead::StartOver { draw, life } => {
            let owned: Vec<ObjectId> = state
                .battlefield_seen()
                .filter(|id| state.object(*id).is_some_and(|o| o.owner == controller))
                .collect();
            let hand = state.zones.list(ZoneLocation::Hand(controller)).clone();
            let graveyard = state
                .zones
                .list(ZoneLocation::Graveyard(controller))
                .clone();
            for card in owned.into_iter().chain(hand).chain(graveyard) {
                put(state, card, ZoneLocation::Library(controller));
            }
            state.shuffle_library(controller);
            let _ = state.draw_cards(controller, usize::from(draw));
            life
        }
    };
    let now = state.players[usize::from(controller.get())].life;
    if life != now {
        state.change_life(controller, life.saturating_sub(now), Cause::Effect);
    }
    true
}

/// Whether the ability can still do what it says.
///
/// Where the source belongs to somebody else, starting over leaves it in
/// play. A loss that starting over does not answer would then be replaced
/// for ever, which nobody could end (CR 732.4 makes it a draw); here the
/// player loses.
fn applies(
    state: &GameState,
    player: PlayerId,
    controller: PlayerId,
    source: ObjectId,
    instead: LossInstead,
) -> bool {
    let Some(object) = state.object(source) else {
        return false;
    };
    if object.zone != crate::zone::Zone::Battlefield {
        return false;
    }
    match instead {
        LossInstead::ExileSource { .. } => true,
        LossInstead::StartOver { draw, .. } => {
            object.owner == controller || answers(state, player, controller, usize::from(draw))
        }
    }
}

/// Whether a player who starts over is no longer losing: poison and
/// commander damage stay, a life total may be locked, `draw` cards may be
/// more than there are, and the rise to the new total is a gain (CR 119.5),
/// which something else may happen instead of.
fn answers(state: &GameState, player: PlayerId, controller: PlayerId, draw: usize) -> bool {
    let poison_limit = if state.two_headed_giant() { 15 } else { 10 };
    let loser = &state.players[usize::from(player.get())];
    let cards = [
        ZoneLocation::Library(controller),
        ZoneLocation::Hand(controller),
        ZoneLocation::Graveyard(controller),
    ]
    .into_iter()
    .map(|zone| state.zones.list(zone).len())
    .sum::<usize>();
    loser.poison < poison_limit
        && loser.commander_damage.iter().all(|(_, dealt)| *dealt < 21)
        && !state.life_total_cant_change(controller)
        && !state.cant_gain_life(controller)
        && state.life_gain_arrives(controller)
        && cards >= draw
}

fn put(state: &mut GameState, card: ObjectId, to: ZoneLocation) {
    let _ = state.move_object(card, to, ZonePosition::Top, Cause::Effect);
}
