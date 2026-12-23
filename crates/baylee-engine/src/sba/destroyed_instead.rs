//! What replaces a destruction besides regeneration and a shield counter:
//! "if … would be destroyed, instead …" of a continuous effect
//! (`Modifier::InsteadOfDestruction`, CR 614.1a) and umbra armor
//! (CR 702.89a).
//!
//! Where several replacements could apply, the permanent's controller
//! chooses among them (CR 616.1), one question each, in the queue of
//! [`super::damage_clearing`].

use crate::choice::{Pending, YesNoPrompt};
use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use crate::event::Cause;
use crate::state::GameState;
use baylee_cards_dsl::{AbilityDef, DestructionInstead, Duration, KeywordSet, Modifier};
use baylee_core::ids::{AbilityRef, DamageSourceRef, EffectId, ObjectId, PlayerId};
use smallvec::SmallVec;

/// One replacement of the destruction of one permanent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Instead {
    /// An effect's own words.
    Ability {
        does: DestructionInstead,
        source: Option<DamageSourceRef>,
        controller: PlayerId,
    },
    /// The umbra armor of this Aura.
    Umbra(DamageSourceRef),
}

pub(crate) type Replacements = SmallVec<[Instead; 2]>;

/// What replaces the destruction of each of several permanents destroyed at
/// once, judged while all of them are there: a source that is destroyed with
/// them saves the others whichever goes first (CR 608.2f, 704.3).
#[derive(Default)]
pub(super) struct Plan(SmallVec<[(DamageSourceRef, Instead); 2]>);

impl Plan {
    pub(super) fn of(state: &GameState, ids: impl IntoIterator<Item = ObjectId>) -> Self {
        Self(
            ids.into_iter()
                .filter_map(|id| state.source_identity(id))
                .flat_map(|permanent| {
                    applying(state, permanent.object)
                        .into_iter()
                        .map(move |instead| (permanent, instead))
                })
                .collect(),
        )
    }
}

/// What replaces the destruction of `id`: as `plan` judged it before the
/// event began, or now.
pub(super) fn of(state: &GameState, id: ObjectId, plan: Option<&Plan>) -> Replacements {
    let Some(plan) = plan else {
        return applying(state, id);
    };
    let permanent = state.source_identity(id);
    plan.0
        .iter()
        .filter(|(saved, _)| Some(*saved) == permanent)
        .map(|(_, instead)| *instead)
        .collect()
}

fn applying(state: &GameState, id: ObjectId) -> Replacements {
    let mut found = Replacements::new();
    let Some(object) = state.object(id) else {
        return found;
    };
    if state.effects.may_change_player_or_sba_rules() {
        for fx in state.effects.iter() {
            let Modifier::InsteadOfDestruction(does) = fx.modifier else {
                continue;
            };
            if !crate::effects::applies_to(state, fx, object) {
                continue;
            }
            // Two that do the same to the permanent alone are no choice.
            let same = |other: &Instead| {
                matches!(does, DestructionInstead::RemoveCountersAndHeal(_))
                    && matches!(other, Instead::Ability { does: seen, .. } if *seen == does)
            };
            if !found.iter().any(same) {
                found.push(Instead::Ability {
                    does,
                    source: fx.source.and_then(|source| state.source_identity(source)),
                    controller: fx.controller,
                });
            }
        }
    }
    found.extend(
        super::umbra_auras(state, id)
            .filter_map(|aura| state.source_identity(aura))
            .map(Instead::Umbra),
    );
    found
}

/// The first of `replacements` that is an effect's own words, applied.
pub(super) fn replace(state: &mut GameState, id: ObjectId, replacements: &[Instead]) -> bool {
    let ability = replacements
        .iter()
        .find(|instead| matches!(instead, Instead::Ability { .. }));
    ability.is_some_and(|instead| {
        apply(state, id, *instead);
        true
    })
}

/// Does what `instead` says in place of the destruction of `id`.
pub(super) fn apply(state: &mut GameState, id: ObjectId, instead: Instead) {
    let (does, source, controller) = match instead {
        Instead::Umbra(aura) => {
            super::save_with_umbra_armor(state, id, aura.object);
            return;
        }
        Instead::Ability {
            does,
            source,
            controller,
        } => (does, source, controller),
    };
    let Some(object) = state.object(id) else {
        return;
    };
    let version = object.version;
    match does {
        DestructionInstead::RemoveCountersAndHeal(kind) => {
            let counters = object.counters.get(kind);
            crate::replacement::remove_counters(state, id, kind, counters);
            if let Some(object) = state.object_mut(id) {
                object.damage = 0;
                object.deathtouched = false;
            }
        }
        DestructionInstead::SacrificeSourceForIndestructible => {
            // A source that can't be sacrificed stays, one destroyed at the
            // same time is gone; the rest happens.
            if let Some(source) = source
                && state.source_identity(source.object) == Some(source)
            {
                let _ = state.sacrifice_object(source.object, Cause::Effect);
            }
            let modifier = Modifier::AddKeyword(KeywordSet::INDESTRUCTIBLE);
            let timestamp = state.next_timestamp();
            state.effects.register(ContinuousEffect {
                id: EffectId::new(0),
                source: source.map(|source| source.object),
                controller,
                origin: EffectOrigin::Resolution,
                layer: modifier.layer(),
                timestamp,
                duration: Duration::UntilEndOfTurn,
                filter: EffectFilter::ObjectIs(id, version),
                modifier,
            });
        }
    }
    state.invalidate_projections();
}

/// "Replace it with this, or with another?", named by the card that would do
/// it.
pub(super) fn question(
    state: &GameState,
    player: PlayerId,
    permanent: ObjectId,
    instead: Instead,
) -> Pending {
    let (source, does) = match instead {
        Instead::Ability { source, does, .. } => (source, Some(does)),
        Instead::Umbra(aura) => (Some(aura), None),
    };
    Pending::YesNo {
        player,
        prompt: YesNoPrompt::UseDamageClearingReplacement { permanent },
        source: source.and_then(|source| {
            let card = state.object_or_departed(source.object)?.card?;
            let index = does
                .and_then(|does| {
                    let list = state.printed_ability_list(source.object)?;
                    let position = list.abilities.iter().position(|ability| {
                        matches!(ability, AbilityDef::Static(says)
                                if says.modifier == Modifier::InsteadOfDestruction(does))
                    })?;
                    u32::try_from(position).ok()
                })
                .unwrap_or(AbilityRef::SYNTHETIC);
            Some(AbilityRef::new(card.index, index))
        }),
    }
}
