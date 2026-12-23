//! What an effect works out once, as it begins to apply (CR 608.2h), and the
//! effects that do not begin before a later turn.

use super::{Resolution, event_object_as_seen};
use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use crate::eval::borrowed;
use crate::state::GameState;
use baylee_cards_dsl::{AtTheStart, Duration, Effect, Modifier, PlayerRel, StaticRule, Whose};
use baylee_core::color::ColorSet;

/// The modifiers `start` turns into now. None when what it reads names no
/// quality: protection from the colors of a colorless object is nothing.
fn worked_out(state: &GameState, res: &Resolution, start: AtTheStart) -> Vec<Modifier> {
    match start {
        AtTheStart::ProtectionFromColorsOf(whose) => {
            let object = match whose {
                Whose::Target => res
                    .targets
                    .first()
                    .and_then(|target| super::subjects::target(state, res, *target))
                    .and_then(|target| state.damage_source(target.object, Some(target.version))),
                Whose::EventObject => event_object_as_seen(state, res),
            };
            borrowed::protections_from_colors(
                object.map_or(ColorSet::EMPTY, |object| object.characteristics().colors),
            )
        }
        AtTheStart::ProtectionFromChosenColor => {
            let chosen = state
                .damage_source(res.source, super::source_version(state, res))
                .and_then(|source| source.chosen_color)
                .and_then(crate::eval::color_of_mana);
            borrowed::protections_from_colors(chosen.map_or(ColorSet::EMPTY, ColorSet::of))
        }
        AtTheStart::ProtectionOf(donors) => {
            borrowed::protections_now(state, donors, res.controller, res.rule_context())
        }
        AtTheStart::LandwalkOf(donors) => {
            borrowed::landwalks_now(state, donors, res.controller, res.rule_context())
        }
    }
}

/// Runs `op`, an effect with a [`Modifier::AsItBegins`], once for each modifier
/// it turns into. The abilities are all given at once: each is a continuous
/// effect that asks nothing, so nothing can come between them.
pub(super) fn begin(state: &mut GameState, res: &mut Resolution, op: Effect, start: AtTheStart) {
    for modifier in worked_out(state, res, start) {
        let concrete = match op {
            Effect::CreateContinuousEffect {
                layer,
                filter,
                duration,
                ..
            } => Effect::CreateContinuousEffect {
                layer,
                filter,
                modifier,
                duration,
            },
            Effect::ModifyTargets { duration, .. } => Effect::ModifyTargets { modifier, duration },
            Effect::ModifyEvent { duration, .. } => Effect::ModifyEvent { modifier, duration },
            _ => return,
        };
        super::immediate::exec_immediate(state, res, concrete);
    }
}

/// Makes the effect of `op` wait for the next turn of each player `whose`
/// names (`Duration::DuringNextTurnOf`). A filter is asked during that turn, so
/// a creature that comes in between is meant too; the targets are these ones.
pub(super) fn wait_for_turn(state: &mut GameState, res: &Resolution, op: Effect, whose: PlayerRel) {
    let (layer, modifier, filters) = match op {
        Effect::CreateContinuousEffect {
            layer,
            filter,
            modifier,
            ..
        } => (layer, modifier, vec![EffectFilter::Dsl(filter)]),
        Effect::ModifyTargets { modifier, .. } => {
            let targets = res
                .targets
                .iter()
                .filter_map(|target| super::continuous_subjects::target(state, res, *target))
                .map(|target| EffectFilter::ObjectIs(target.object, target.version))
                .collect();
            (modifier.layer(), modifier, targets)
        }
        _ => return,
    };
    let modifier = match modifier {
        Modifier::Rule(StaticRule::AttacksItsSource { .. }) => {
            let Some(source) = super::subjects::source(state, res) else {
                return;
            };
            Modifier::Rule(StaticRule::AttacksItsSource {
                version: source.version,
            })
        }
        other => other,
    };
    let timestamp = state.next_timestamp();
    for player in super::players_of(whose, state, res.controller, res) {
        for &filter in &filters {
            state.effects.wait_for_turn(
                player,
                ContinuousEffect {
                    id: baylee_core::ids::EffectId::new(0),
                    source: Some(res.source),
                    controller: res.controller,
                    origin: EffectOrigin::Resolution,
                    layer,
                    timestamp,
                    duration: Duration::UntilEndOfTurn,
                    filter,
                    modifier,
                },
            );
        }
    }
}
