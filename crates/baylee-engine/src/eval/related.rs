//! One group of targets that stand in a relation to one another
//! ([`TargetConstraint::Related`]): "two target creatures controlled by
//! different players", "up to six target creature cards with different names".
//!
//! Each relation that holds for a group holds for every part of it, so a
//! group that breaks one can't be mended by another target.

use crate::object::GameObject;
use crate::state::{GameState, NAMELESS};
use baylee_cards_dsl::{TargetConstraint, TargetRelation, TargetReq};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};
use baylee_core::types::{SubtypeSet, TypeSet};
use smallvec::SmallVec;

/// The relation a requirement holds its targets to.
#[must_use]
pub(crate) const fn relation(req: TargetReq) -> Option<TargetRelation> {
    match req.constraint() {
        Some(TargetConstraint::Related(relation)) => Some(relation),
        _ => None,
    }
}

/// Who controls a permanent or spell; a card anywhere else has an owner.
fn side(object: &GameObject) -> PlayerId {
    use crate::zone::Zone;
    match object.zone {
        Zone::Battlefield | Zone::Stack => object.controller,
        _ => object.zone_owner.unwrap_or(object.owner),
    }
}

/// Whether `relation` is one thing all of its targets have, and not something
/// between every two of them.
const fn in_common(relation: TargetRelation) -> bool {
    matches!(
        relation,
        TargetRelation::SharesCardType
            | TargetRelation::SharesPermanentType
            | TargetRelation::SharesCreatureType
    )
}

/// Whether `relation` holds for all of `group` together.
pub(crate) fn holds(relation: TargetRelation, group: &[&GameObject]) -> bool {
    if group.len() < 2 {
        return true;
    }
    let every_two = |apart: fn(&GameObject, &GameObject) -> bool| {
        group
            .iter()
            .enumerate()
            .all(|(at, one)| group[at + 1..].iter().all(|other| apart(one, other)))
    };
    let types = |object: &&GameObject| object.characteristics().types;
    let common = group
        .iter()
        .map(types)
        .fold(types(&group[0]), TypeSet::intersection);
    match relation {
        TargetRelation::DifferentControllers => every_two(|a, b| side(a) != side(b)),
        // CR 201.2b: an object with no name has no different one either.
        TargetRelation::DifferentNames => every_two(|a, b| {
            let (a, b) = (a.characteristics().name, b.characteristics().name);
            a != b && a != NAMELESS && b != NAMELESS
        }),
        TargetRelation::SameToughness => {
            every_two(|a, b| a.characteristics().toughness == b.characteristics().toughness)
        }
        TargetRelation::OneOfEachCardType => {
            let types: Vec<TypeSet> = group.iter().map(types).collect();
            each_takes_one(&types, TypeSet::EMPTY)
        }
        TargetRelation::SharesCardType => !common.is_empty(),
        // CR 110.4a: kindred is a card type and no permanent type.
        TargetRelation::SharesPermanentType => !common.difference(TypeSet::KINDRED).is_empty(),
        TargetRelation::SharesCreatureType => !group
            .iter()
            .fold(SubtypeSet::ALL_CREATURE, |shared, object| {
                shared.intersection(object.characteristics().subtypes)
            })
            .is_empty(),
    }
}

/// Whether each of `left` can take one of its card types that is neither in
/// `taken` nor taken by another (CR 205.2a lists the types).
fn each_takes_one(left: &[TypeSet], taken: TypeSet) -> bool {
    const KINDS: [TypeSet; 9] = [
        TypeSet::ARTIFACT,
        TypeSet::BATTLE,
        TypeSet::CREATURE,
        TypeSet::ENCHANTMENT,
        TypeSet::INSTANT,
        TypeSet::KINDRED,
        TypeSet::LAND,
        TypeSet::PLANESWALKER,
        TypeSet::SORCERY,
    ];
    let Some((next, rest)) = left.split_first() else {
        return true;
    };
    KINDS.into_iter().any(|kind| {
        next.contains(kind) && !taken.contains(kind) && each_takes_one(rest, taken.union(kind))
    })
}

/// The targets of an announced group that its relation leaves legal as the
/// spell or ability resolves (CR 608.2b). A target that left is judged by what
/// it last was, so what stayed is still held to it: a creature and the one
/// that shared its controller are both illegal, although one of them is gone.
///
/// A relation between every two takes the targets that break it and leaves a
/// third one; a thing they all share is there for the group or for none.
pub(crate) fn keep(
    state: &GameState,
    relation: TargetRelation,
    announced: &[DamageSourceRef],
    legal: &mut SmallVec<[ObjectId; 2]>,
) {
    let group: Vec<&GameObject> = announced
        .iter()
        .filter_map(|target| state.damage_source(target.object, Some(target.version)))
        .collect();
    if holds(relation, &group) {
        return;
    }
    legal.retain(|id| {
        !in_common(relation)
            && group
                .iter()
                .find(|object| object.id == *id)
                .is_some_and(|one| {
                    group
                        .iter()
                        .all(|other| other.id == one.id || holds(relation, &[*one, *other]))
                })
    });
}

/// Whether `chosen`, for which the relation holds, grows to `least` targets
/// with some of `rest`.
fn reaches<'a>(
    relation: TargetRelation,
    chosen: &mut Vec<&'a GameObject>,
    rest: &[&'a GameObject],
    least: usize,
) -> bool {
    chosen.len() >= least
        || rest.iter().enumerate().any(|(at, next)| {
            if chosen.iter().any(|object| object.id == next.id) {
                return false;
            }
            chosen.push(next);
            let ok = holds(relation, chosen) && reaches(relation, chosen, &rest[at + 1..], least);
            chosen.pop();
            ok
        })
}

/// The objects of `pool` that can be named after `group` and leave a way to
/// `least` targets in all: the one answer to what a step offers, and to
/// whether the spell or ability has its targets at all.
pub(crate) fn joinable(
    state: &GameState,
    relation: TargetRelation,
    group: &[ObjectId],
    pool: &[ObjectId],
    least: u32,
) -> Vec<ObjectId> {
    let least = usize::try_from(least).unwrap_or(usize::MAX);
    let objects = |ids: &[ObjectId]| -> Vec<&GameObject> {
        ids.iter().filter_map(|id| state.object(*id)).collect()
    };
    let mut chosen = objects(group);
    let rest = objects(pool);
    rest.iter()
        .filter(|next| {
            if group.contains(&next.id) {
                return false;
            }
            chosen.push(next);
            let ok = holds(relation, &chosen) && reaches(relation, &mut chosen, &rest, least);
            chosen.pop();
            ok
        })
        .map(|object| object.id)
        .collect()
}

/// Leaves in `options` what a first target may be, where `req` relates its
/// targets; any other requirement leaves them as they are.
pub(crate) fn retain(state: &GameState, req: TargetReq, least: u32, options: &mut Vec<ObjectId>) {
    if let Some(relation) = relation(req) {
        *options = joinable(state, relation, &[], options, least);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::synthetic::{SyntheticLookup, preset};
    use crate::object::ObjectKind;
    use crate::zone::ZoneLocation;
    use baylee_core::generated::subtypes::creature::{BEAR, ELF, WOLF};
    use baylee_core::ids::SubtypeId;

    /// Permanents of one player, by name (none is no name), card types,
    /// creature types and toughness.
    fn table(cards: &[(Option<&str>, TypeSet, &[SubtypeId], i16)]) -> (GameState, Vec<ObjectId>) {
        let mut state =
            GameState::from_preset(&preset(7301, &[]), &SyntheticLookup::new(vec![])).unwrap();
        let ids = cards
            .iter()
            .map(|&(name, types, kinds, toughness)| {
                let name = name.map_or(NAMELESS, |name| state.names.intern(name));
                let id = state.create_bare(
                    PlayerId::new(0),
                    ObjectKind::Permanent,
                    name,
                    ZoneLocation::Battlefield,
                );
                let object = state.object_mut(id).unwrap();
                let mut base = (*object.base).clone();
                base.types = types;
                base.subtypes = SubtypeSet::from_slice(kinds);
                base.toughness = Some(toughness);
                object.base = std::sync::Arc::new(base);
                id
            })
            .collect();
        state.invalidate_projections();
        state.refresh_characteristics();
        (state, ids)
    }

    fn hold(state: &GameState, relation: TargetRelation, ids: &[ObjectId]) -> bool {
        let group: Vec<_> = ids.iter().filter_map(|id| state.object(*id)).collect();
        assert_eq!(group.len(), ids.len());
        holds(relation, &group)
    }

    /// Kindred is a card type and no permanent type (CR 110.4a); a thing in
    /// common is one all of them have, not one each two have; and an object
    /// without a name has no different one (CR 201.2b).
    #[test]
    fn each_relation_reads_its_own_words() {
        use TargetRelation as R;
        const TOOL: TypeSet = TypeSet::ARTIFACT;
        let kindred = |types: TypeSet| types.union(TypeSet::KINDRED);
        let (state, ids) = table(&[
            (Some("Kindred Tool"), kindred(TOOL), &[], 1),
            (Some("Kindred Law"), kindred(TypeSet::ENCHANTMENT), &[], 1),
            (
                Some("Tool Bear"),
                TOOL.union(TypeSet::CREATURE),
                &[BEAR, ELF],
                2,
            ),
            (Some("Wolf"), TypeSet::CREATURE, &[WOLF, BEAR], 2),
            (Some("Elf"), TypeSet::CREATURE, &[ELF, WOLF], 3),
            (None, TypeSet::CREATURE, &[], 2),
            (Some("Wolf"), TypeSet::CREATURE, &[], 3),
        ]);
        let [tool, law, tool_bear, wolf, elf, blank, other_wolf] = ids[..] else {
            panic!("seven of them")
        };
        for (relation, group, expected) in [
            (R::SharesCardType, &[tool, law][..], true),
            (R::SharesPermanentType, &[tool, law], false),
            (R::SharesPermanentType, &[tool, tool_bear], true),
            // Artifact with one, creature with the other.
            (R::SharesCardType, &[tool, tool_bear, wolf], false),
            // Bear, wolf and elf, each in two of the three.
            (R::SharesCreatureType, &[tool_bear, wolf], true),
            (R::SharesCreatureType, &[wolf, elf], true),
            (R::SharesCreatureType, &[tool_bear, wolf, elf], false),
            (R::SharesCreatureType, &[wolf, blank], false),
            (R::DifferentNames, &[wolf, elf], true),
            (R::DifferentNames, &[wolf, other_wolf], false),
            (R::DifferentNames, &[wolf, blank], false),
            (R::SameToughness, &[tool_bear, wolf, blank], true),
            (R::SameToughness, &[wolf, elf], false),
            (R::DifferentControllers, &[wolf, elf], false),
            (R::DifferentControllers, &[wolf], true),
        ] {
            assert_eq!(hold(&state, relation, group), expected, "{relation:?}");
        }
    }

    /// A target is offered only where the least number can still be reached
    /// with it, and for an open number each one can.
    #[test]
    fn what_leads_nowhere_is_not_offered() {
        let (state, ids) = table(&[
            (Some("One"), TypeSet::CREATURE, &[BEAR], 1),
            (Some("Two"), TypeSet::CREATURE, &[BEAR], 1),
            (Some("Three"), TypeSet::CREATURE, &[WOLF], 2),
        ]);
        let from = |group: &[ObjectId], least| {
            joinable(
                &state,
                TargetRelation::SharesCreatureType,
                group,
                &ids,
                least,
            )
        };
        assert_eq!(from(&[], 2), ids[..2]);
        assert_eq!(from(&[], 0), ids);
        assert_eq!(from(&[ids[0]], 2), ids[1..2]);
        assert!(from(&[], 3).is_empty());
    }
}
