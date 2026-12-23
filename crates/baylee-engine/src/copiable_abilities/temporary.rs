//! Sparse restoration of temporary copies, including announced spell choices.
//!
//! Only an object actually becoming a temporary copy allocates a snapshot.
//! Keeping this on the state avoids another pointer on every stack ability.

use super::CopyLasts;
use crate::object::{GameObject, ObjectKind, PaidRecord, Rider};
use crate::state::GameState;
use baylee_core::ids::{DamageSourceRef, EffectId, ObjectId};

/// A permanent that is a copy until some player's next turn, perhaps several
/// times over.
#[derive(Clone, Debug)]
pub(crate) struct LastingCopies {
    /// The incarnation that became one.
    pub of: DamageSourceRef,
    /// It with no temporary copy effect at all.
    pub before: Box<GameObject>,
    /// Each such copy effect with what the permanent was under it, in the
    /// order they began.
    pub copies: Vec<(EffectId, Box<GameObject>)>,
}

/// Remembers what the end of the new copy brings back. For a lasting one that
/// is the return value, which [`keep`] takes with the effect it belongs to.
pub(super) fn prepare(
    state: &mut GameState,
    source: ObjectId,
    target: DamageSourceRef,
    lasts: CopyLasts,
    entering: bool,
) -> Option<Box<GameObject>> {
    let mut before = None;
    match lasts {
        CopyLasts::UntilEndOfTurn => {
            if let Some(object) = state.object(source) {
                let identity = DamageSourceRef {
                    object: source,
                    version: object.version.wrapping_add(u32::from(entering)),
                };
                if !state
                    .temporary_copy_origins
                    .iter()
                    .any(|(id, _)| *id == identity)
                {
                    let original = Box::new(object.clone());
                    state.temporary_copy_origins.push((identity, original));
                }
            }
        }
        CopyLasts::UntilNextTurnOf(_) => {
            before = state.object(source).cloned().map(Box::new);
        }
        CopyLasts::Indefinitely => {
            // A permanent copy supersedes every temporary copy of this recipient.
            state
                .temporary_copy_origins
                .retain(|(id, _)| id.object != source);
            state
                .lasting_copies
                .retain(|lasting| lasting.of.object != source);
        }
    }
    let spell = state
        .source_object(target)
        .filter(|object| {
            object.zone == crate::zone::Zone::Stack && object.kind != ObjectKind::AbilityOnStack
        })
        .cloned();
    if let Some(spell) = spell
        && let Some(object) = state.object_mut(source)
    {
        copy_decisions(object, &spell);
        // Copying choices does not copy actual mana expenditure or create a cast.
        object.paid = spell.paid.as_ref().map(|paid| {
            Box::new(PaidRecord {
                discarded: paid.discarded.clone(),
                sacrificed_lki: paid.sacrificed_lki,
                sacrificed: paid.sacrificed,
                source_after_cost: paid.source_after_cost,
                tapped: paid.tapped,
                ..PaidRecord::default()
            })
        });
    }
    before
}

/// Files the lasting copy `effect`, which `source` has just become.
pub(super) fn keep(
    state: &mut GameState,
    source: ObjectId,
    effect: EffectId,
    before: Box<GameObject>,
) {
    let Some(object) = state.object(source) else {
        return;
    };
    let of = DamageSourceRef {
        object: source,
        version: object.version,
    };
    let copy = (effect, Box::new(object.clone()));
    if let Some(lasting) = state.lasting_copies.iter_mut().find(|l| l.of == of) {
        lasting.copies.push(copy);
        return;
    }
    // Under a copy that ends this turn lies what the permanent really is.
    let before = state
        .temporary_copy_origins
        .iter()
        .find(|(id, _)| *id == of)
        .map_or(before, |(_, original)| original.clone());
    state.lasting_copies.push(LastingCopies {
        of,
        before,
        copies: vec![copy],
    });
}

/// Ends the lasting copies whose effect is over, and forgets those of
/// permanents that are gone. A turn begins with nothing copied "until end of
/// turn", so what is left on top is the latest of the others.
pub(crate) fn end_lasting(state: &mut GameState) {
    let mut reverted = Vec::new();
    for mut lasting in std::mem::take(&mut state.lasting_copies) {
        let of = lasting.of;
        if state
            .object(of.object)
            .is_none_or(|object| object.version != of.version)
        {
            continue;
        }
        let latest = lasting.copies.last().map(|(effect, _)| *effect);
        lasting
            .copies
            .retain(|(effect, _)| state.effects.contains(*effect));
        let now = lasting.copies.last();
        if now.map(|(effect, _)| *effect) != latest {
            let back = now.map_or(&lasting.before, |(_, itself)| itself).clone();
            put_back(state, of, back);
            reverted.push(of.object);
        }
        if !lasting.copies.is_empty() {
            state.lasting_copies.push(lasting);
        }
    }
    if !reverted.is_empty() {
        drop_copied_statics(state, &reverted);
        state.invalidate_projections();
    }
}

/// Takes back what the copied text of these permanents registered for as long
/// as they are on the battlefield; the next pass registers what they say now.
pub(crate) fn drop_copied_statics(state: &mut GameState, reverted: &[ObjectId]) {
    if reverted.is_empty() {
        return;
    }
    state.effects.remove_where(|fx| {
        fx.duration == baylee_cards_dsl::Duration::WhileSourceOnBattlefield
            && fx.source.is_some_and(|source| reverted.contains(&source))
    });
    state
        .replacement_rules
        .retain(|entry| !reverted.contains(&entry.source));
}

/// The lasting copy effect `id` is under, if one is the latest of its copies.
pub(crate) fn lasting_on_top(state: &mut GameState, id: ObjectId) -> Option<&mut GameObject> {
    let object = state.object(id)?;
    if object.own_abilities_until_eot {
        return None;
    }
    let of = DamageSourceRef {
        object: id,
        version: object.version,
    };
    let lasting = state.lasting_copies.iter_mut().find(|l| l.of == of)?;
    lasting.copies.last_mut().map(|(_, itself)| &mut **itself)
}

fn copy_decisions(object: &mut GameObject, original: &GameObject) {
    object.x_value = original.x_value;
    object.times_kicked = original.times_kicked;
    object
        .riders
        .retain(|rider| !matches!(rider, Rider::KickedMask(_)));
    if let Some(mask) = original.kicked_mask() {
        object.riders.push(Rider::KickedMask(mask));
    }
    object.replicated = original.replicated;
    object.alt_cast = original.alt_cast;
    object.mode_index = original.mode_index;
    object.modes = original.modes;
    object.chosen_player = original.chosen_player;
    object.targets.clone_from(&original.targets);
    object.set_target_req(original.target_req());
    object.target_players = original.target_players;
    object.second.clone_from(&original.second);
}

/// Restore only copied rules and decisions; counters, damage and control persist.
pub(crate) fn restore(state: &mut GameState) {
    for (identity, original) in std::mem::take(&mut state.temporary_copy_origins) {
        // A lasting copy goes on, whichever of the two began first.
        let original = state
            .lasting_copies
            .iter()
            .find(|lasting| lasting.of == identity)
            .and_then(|lasting| lasting.copies.last())
            .map_or(original, |(_, itself)| itself.clone());
        put_back(state, identity, original);
    }
}

fn put_back(state: &mut GameState, identity: DamageSourceRef, original: Box<GameObject>) {
    let Some(object) = state
        .object_mut(identity.object)
        .filter(|object| object.version == identity.version)
    else {
        return;
    };
    object.own_abilities.clone_from(&original.own_abilities);
    object.own_origin = original.own_origin;
    object
        .riders
        .retain(|rider| !matches!(rider, Rider::RulesAcquisition(_)));
    let acquisition = original.rules_acquisition();
    if acquisition != 0 {
        object.riders.push(Rider::RulesAcquisition(acquisition));
    }
    object.refresh_chosen_name();
    copy_decisions(object, &original);
    object.paid = original.paid;
}
