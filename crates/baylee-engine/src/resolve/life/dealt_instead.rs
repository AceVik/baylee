//! Damage a resolved effect sends to somebody else, for the rest of the turn
//! or the next time (CR 614.9).

use super::{origin, recipients};
use crate::event::DamageTarget;
use crate::prevention::{
    ChosenSource, RedirectDestination, Shield, ShieldKind, ShieldSourceFilter, Shielded,
};
use crate::resolve::Resolution;
use crate::state::GameState;
use baylee_cards_dsl::{DealtBy, DealtInstead, DealtInsteadTo, DealtTo, Filter, TargetSpec};
use baylee_core::ids::DamageSourceRef;

/// Settles who is meant and lets the replacement stand until cleanup. Somebody
/// who is gone already has no damage taken from them and is dealt none.
pub(crate) fn exec(state: &mut GameState, res: &Resolution, what: &'static DealtInstead) {
    if let Some(shield) = shield(state, res, what) {
        let origin = origin(state, res);
        state.shields.push_from(shield, Some(origin));
    }
}

fn shield(state: &GameState, res: &Resolution, what: &'static DealtInstead) -> Option<Shield> {
    let you = res.controller;
    let protects = match what.from {
        DealtTo::Anything => Shielded::Everything,
        DealtTo::Permanent(target) => {
            let object = permanent(state, res, target)?;
            Shielded::Object(object.object, object.version)
        }
        DealtTo::You => Shielded::Player(you),
        DealtTo::YouAnd(target) => match permanent(state, res, target) {
            Some(object) => Shielded::PlayerAndObject(you, object.object, object.version),
            None => Shielded::Player(you),
        },
        DealtTo::YouAndYours(filter) => {
            Shielded::PlayerAndMatching(you, filter, res.rule_context())
        }
        DealtTo::AnOpponent => Shielded::OpponentsOf(you),
    };
    let source = match what.by {
        DealtBy::Anything => None,
        DealtBy::Object(target) => Some(ShieldSourceFilter::Exact(ChosenSource::new_with_context(
            state,
            permanent(state, res, target)?,
            &Filter::Any,
            you,
            res.rule_context(),
        )?)),
        DealtBy::Matching(sources) => {
            let context = res.rule_context();
            let chosen = state.object(context.source);
            Some(ShieldSourceFilter::Matching {
                sources,
                chosen_color: chosen.and_then(|o| o.chosen_color),
                chosen_subtype: chosen.and_then(|o| o.chosen_subtype),
                text: context.text,
                this: context.source,
            })
        }
    };
    let to = match what.to {
        DealtInsteadTo::Target(target) => match *recipients(state, res, you, target).first()? {
            DamageTarget::Object(id) => RedirectDestination::Object(state.source_identity(id)?),
            DamageTarget::Player(player) => RedirectDestination::Player(player),
        },
        DealtInsteadTo::You => RedirectDestination::Player(you),
        DealtInsteadTo::ItsController => RedirectDestination::SourceController,
    };
    Some(Shield {
        protects,
        kind: ShieldKind::DealtInstead {
            source,
            combat_only: what.combat_only,
            next: what.next,
            to,
        },
        controller: you,
    })
}

fn permanent(state: &GameState, res: &Resolution, target: TargetSpec) -> Option<DamageSourceRef> {
    if matches!(target, TargetSpec::ThisObject) {
        return crate::resolve::subjects::source(state, res);
    }
    let DamageTarget::Object(id) = *recipients(state, res, res.controller, target).first()? else {
        return None;
    };
    state.source_identity(id)
}
