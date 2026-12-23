//! "If you would lose the game, instead …" as a static ability
//! ([`Modifier::InsteadOfLosing`]; CR 614.1a, 104.3).

use baylee_cards_dsl::{LossInstead, Modifier};
use baylee_core::ids::{EffectId, ObjectId, PlayerId};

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
            drop_departed_life_rules(state);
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

/// What a permanent said about life totals ends with it, and the new total
/// comes after the permanents have gone. The sweep that ends every such
/// effect (`GameState::sync_board_rules`) runs once the replacement is over;
/// the others wait for it, for triggers may still look back at them.
fn drop_departed_life_rules(state: &mut GameState) {
    let gone: Vec<EffectId> = state
        .effects
        .iter()
        .filter(|fx| {
            matches!(
                fx.modifier,
                Modifier::LifeGainNoLifeInstead { .. }
                    | Modifier::LifeGainDrawsInstead { .. }
                    | Modifier::ModifyLifeGain { .. }
                    | Modifier::LifeTotalCantChange { .. }
                    | Modifier::PlayersCantGainLife(_)
            ) && !crate::effects::source_is_present(state, fx)
        })
        .map(|fx| fx.id)
        .collect();
    if !gone.is_empty() {
        state.effects.remove_where(|fx| gone.contains(&fx.id));
    }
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
        LossInstead::StartOver { draw, life } => {
            object.owner == controller
                || answers(state, player, controller, usize::from(draw), life)
        }
    }
}

/// Whether a player who starts over, at `life` and with `draw` cards, is no
/// longer losing. Poison and commander damage stay.
///
/// Only a player losing for their life total needs the new one. The rise to
/// it is a gain (CR 119.5), so it does not come where the total is locked or
/// something else happens instead of a gain. Effects that change how much it
/// is are no obstacle in any order: each leaves it a gain, and the player
/// says the order before losses are looked for again. Cards drawn instead of
/// it are drawn from the same library as the `draw`.
///
/// No `COMPAT` branch: the whole replacement came with rules revision 6, and
/// no game recorded below it has a card that says so.
fn answers(
    state: &GameState,
    player: PlayerId,
    controller: PlayerId,
    draw: usize,
    life: i32,
) -> bool {
    let poison_limit = if state.two_headed_giant() { 15 } else { 10 };
    let loser = &state.players[usize::from(player.get())];
    let dying = loser.life <= 0 && !state.no_loss_for_zero_life(player);
    let rise = life.saturating_sub(state.players[usize::from(controller.get())].life);
    let locked = state.life_total_cant_change(controller) || state.cant_gain_life(controller);
    let (arrives, instead) = if rise > 0 && !locked {
        state.gain_once_theirs_is_gone(controller, rise)
    } else {
        (!locked, 0)
    };
    let held = [
        ZoneLocation::Library(controller),
        ZoneLocation::Hand(controller),
        ZoneLocation::Graveyard(controller),
    ]
    .into_iter()
    .map(|zone| state.zones.list(zone).len())
    .sum::<usize>();
    let in_play = state
        .battlefield_seen()
        .filter_map(|id| state.object(id))
        .filter(|o| o.owner == controller && o.is_card())
        .count();
    loser.poison < poison_limit
        && loser.commander_damage.iter().all(|(_, dealt)| *dealt < 21)
        && (arrives || !dying)
        && [draw, instead]
            .into_iter()
            .map(|cards| state.most_draws_once_theirs_is_gone(controller, cards))
            .fold(0, usize::saturating_add)
            <= held + in_play
}

fn put(state: &mut GameState, card: ObjectId, to: ZoneLocation) {
    let _ = state.move_object(card, to, ZonePosition::Top, Cause::Effect);
}
