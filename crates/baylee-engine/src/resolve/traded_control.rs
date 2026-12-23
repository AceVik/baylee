//! Control handed over in both directions at once: [`Effect::TradeAll`] and
//! [`Effect::ExchangeControlWithSpell`] (CR 701.12).
//!
//! [`Effect::TradeAll`]: baylee_cards_dsl::Effect::TradeAll
//! [`Effect::ExchangeControlWithSpell`]: baylee_cards_dsl::Effect::ExchangeControlWithSpell

use super::wave14d::apply_gain_control_ex;
use super::{Resolution, players_of, subjects};
use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use crate::event::Cause;
use crate::object::ObjectKind;
use crate::state::GameState;
use crate::zone::Zone;
use baylee_cards_dsl::{
    Duration, KeywordSet, Layer, Modifier, PlayerRel, TargetSpec, TradedPermanents,
};
use baylee_core::ids::{DamageSourceRef, EffectId, PlayerId};

/// Each of the two gains control of what the other controls. Both sides are
/// written down before either changes hands, so nothing comes back.
pub(super) fn trade_all(
    state: &mut GameState,
    res: &Resolution,
    traded: &'static TradedPermanents,
) {
    let you = res.controller;
    let Some(other) = players_of(traded.with, state, you, res)
        .into_iter()
        .find(|player| *player != you)
    else {
        return;
    };
    let of = |state: &GameState, player: PlayerId| -> Vec<DamageSourceRef> {
        state
            .battlefield_seen()
            .filter_map(|id| state.object(id))
            .filter(|object| {
                object.controller == player
                    && super::matches_in_resolution(traded.filter, state, object, you, res, None)
            })
            .map(|object| DamageSourceRef {
                object: object.id,
                version: object.version,
            })
            .collect()
    };
    let (yours, theirs) = (of(state, you), of(state, other));
    apply_gain_control_ex(state, res, &yours, other, traded.duration, false, false);
    apply_gain_control_ex(state, res, &theirs, you, traded.duration, false, false);
    let both = || {
        yours
            .iter()
            .chain(&theirs)
            .copied()
            .collect::<Vec<DamageSourceRef>>()
    };
    if traded.untap {
        for permanent in both() {
            if subjects::on_battlefield(state, permanent)
                && state.set_tapped(permanent.object, false)
            {
                state.record_tap_event(permanent.object, false, Cause::Effect);
            }
        }
    }
    if traded.haste_until_eot {
        let timestamp = state.next_timestamp();
        for permanent in both() {
            if !subjects::on_battlefield(state, permanent) {
                continue;
            }
            state.effects.register(ContinuousEffect {
                id: EffectId::new(0),
                source: Some(res.source),
                controller: you,
                origin: EffectOrigin::Resolution,
                layer: Layer::Ability,
                timestamp,
                duration: Duration::UntilEndOfTurn,
                filter: EffectFilter::ObjectIs(permanent.object, permanent.version),
                modifier: Modifier::AddKeyword(KeywordSet::HASTE),
            });
        }
        state.refresh_characteristics();
    }
}

/// The source and a spell exchange controllers, or nothing happens
/// (CR 701.12a): not without either of them, nor when one player controls
/// both (CR 701.12b), nor when the permanent may not be given away.
pub(super) fn with_spell(state: &mut GameState, res: &Resolution, spell: TargetSpec) {
    let Some(permanent) =
        subjects::source(state, res).filter(|source| subjects::on_battlefield(state, *source))
    else {
        return;
    };
    let Some(spell) = super::zones::spec_object(state, res, spell).filter(|id| {
        state
            .object(*id)
            .is_some_and(|o| o.zone == Zone::Stack && o.kind == ObjectKind::Spell)
    }) else {
        return;
    };
    let controller = |id| state.object(id).map(|o| o.controller);
    let (Some(first), Some(second)) = (controller(permanent.object), controller(spell)) else {
        return;
    };
    if first == second
        || state.has_left(first)
        || state.has_left(second)
        || !crate::permanent_guards::can_gain_control(state, permanent.object, second)
    {
        return;
    }
    apply_gain_control_ex(
        state,
        res,
        &[permanent],
        second,
        Duration::Indefinitely,
        false,
        false,
    );
    if let Some(object) = state.object_mut(spell) {
        object.set_controller(first);
        state.board_state_changed();
    }
}
