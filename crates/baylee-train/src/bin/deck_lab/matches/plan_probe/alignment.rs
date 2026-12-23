//! Project into the entity axis used by the policy. Global and seat
//! tokens are prepended inside the graph, never on this input axis.

use super::{EntityFrame, Plan, PlayerView, own_card};
use baylee_core::ids::CardIndex;
use baylee_train::features4::{ENTITY_FEAT_WIDTH, EncodedState4, EntityZone4, pack_object_id};
use std::collections::{BTreeMap, BTreeSet};

#[cfg(all(test, feature = "onnx"))]
pub(super) mod relations;

type Identity = (EntityZone4, CardIndex, u8);

/// Key on the whole object handle, including generation. Keep collisions
/// masked even if one of the occurrences looks like our card.
fn visible(view: &PlayerView) -> BTreeMap<u64, Option<Identity>> {
    let mut objects = BTreeMap::new();
    let mut add = |id, identity| {
        objects
            .entry(pack_object_id(id))
            .and_modify(|slot| *slot = None)
            .or_insert(identity);
    };
    for obj in &view.hand {
        add(
            obj.id,
            Some((EntityZone4::Hand, obj.card.index, obj.card.face)),
        );
    }
    for obj in &view.battlefield {
        let card =
            own_card(view, obj).map(|card| (EntityZone4::Battlefield, card.index, card.face));
        add(obj.id, card);
    }
    objects
}

fn aligned_card(
    state: &EncodedState4,
    row: usize,
    objects: &BTreeMap<u64, Option<Identity>>,
) -> Option<CardIndex> {
    let rep = state.entity_object_ids.get(row)?;
    let identity = objects.get(rep).copied().flatten()?;
    let (zone, id, face) = identity;
    // The encoder carries active rules for copied objects. Only attribute
    // the registered spell when both card and face agree with the view.
    if *state.entity_zone_ids.get(row)? != zone as u8
        || *state.entity_rel_controller.get(row)? != 0
        || *state.entity_card_ids.get(row)? != id.get()
        || *state.entity_face_ids.get(row)? != face
        || *state.entity_token_ids.get(row)? != 0
    {
        return None;
    }
    if state.entity_group_members.is_empty() {
        // Legacy E5/E6 encodes one object per row without a group table.
        return (state.entity_feat.get(row)?.len() == ENTITY_FEAT_WIDTH).then_some(id);
    }
    let members = state.entity_group_members.get(row)?;
    if members.first() != Some(rep) {
        return None;
    }
    if members.len() > 1 {
        let mut unique = BTreeSet::new();
        if zone != EntityZone4::Battlefield
            || !members.iter().all(|member| {
                unique.insert(*member) && objects.get(member) == Some(&Some(identity))
            })
        {
            return None;
        }
    }
    Some(id)
}

pub(in crate::matches) fn project(
    plan: &Plan,
    view: &PlayerView,
    state: &EncodedState4,
) -> EntityFrame {
    let objects = visible(view);
    // StepRow::pack reserves a masked row when the entity axis is empty.
    let mut entities = vec![None; state.entity_feat.len().max(1)];
    for (row, slot) in entities
        .iter_mut()
        .enumerate()
        .take(state.entity_feat.len())
    {
        *slot = aligned_card(state, row, &objects).and_then(|id| plan.features(id));
    }
    EntityFrame {
        turn: view.turn,
        entities,
    }
}
