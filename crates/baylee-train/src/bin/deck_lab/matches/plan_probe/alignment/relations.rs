//! Offline cast-to-battlefield relations from the acting player's view.
//! A match describes a printed interaction. It does not predict resolution.
use super::{EntityZone4, aligned_card, pack_object_id, visible};
use baylee_cards::dsl::{
    AbilityDef, Amount, CounterKind, Effect, Filter, KeywordSet, Trigger, TriggerZone,
};
use baylee_core::ids::CardIndex;
use baylee_core::types::{SubtypeSet, TypeSet};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_train::card_revision::card;
use baylee_train::features4::{EncodedCandidates4, EncodedState4};
use baylee_view::{HandObject, PlayerView, PublicObject};
use std::collections::BTreeMap;

#[cfg(test)]
mod corpus;
mod coverage;
mod hand;
mod lord;
mod mana_counts;
mod sources;
pub(in crate::matches::plan_probe) use coverage::CastCoverage;
pub(in crate::matches::plan_probe) use lord::lord_counts;
pub(in crate::matches::plan_probe) use mana_counts::mana_cast_counts;

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub(in crate::matches::plan_probe) struct Link {
    pub candidate: usize,
    pub partner: usize,
    pub copies: usize,
    pub shared_type: bool,
    pub entry_counter: Option<bool>,
    pub mana_cast_counter: Option<bool>,
    pub subtype_bonus: Option<bool>,
}

/// Count a partner group only on the axis that can classify it. A known
/// miss keeps its denominator, while no recognized sources leave a mask.
fn known_counts(
    links: &[Link],
    candidates: usize,
    outcome: impl Fn(&Link) -> Option<bool>,
) -> Vec<Option<[usize; 2]>> {
    let mut rows = vec![None; candidates];
    for link in links {
        if let Some(matches) = outcome(link) {
            let row = rows[link.candidate].get_or_insert([0; 2]);
            row[0] += link.copies;
            if matches {
                row[1] += link.copies;
            }
        }
    }
    rows
}

/// Number of described partners, shared creature types (one per matching
/// permanent), recognized trigger outcomes, and positive trigger matches.
/// A candidate with no usable links has no vector. An unsupported printed
/// ability contributes to the first two axes only.
pub(in crate::matches::plan_probe) fn candidate_counts(
    links: &[Link],
    candidates: usize,
) -> Vec<Option<[usize; 4]>> {
    let mut rows = vec![None; candidates];
    for link in links {
        let row = rows[link.candidate].get_or_insert([0; 4]);
        row[0] += link.copies;
        if link.shared_type {
            row[1] += link.copies;
        }
        if let Some(matches) = link.entry_counter {
            row[2] += link.copies;
            if matches {
                row[3] += link.copies;
            }
        }
    }
    rows
}

#[test]
fn counts_keep_known_misses_separate_from_unknowns_and_missing_rows() {
    let link = |candidate, partner, copies, shared_type, entry_counter| Link {
        candidate,
        partner,
        copies,
        shared_type,
        entry_counter,
        mana_cast_counter: None,
        subtype_bonus: None,
    };
    let links = [
        link(1, 4, 2, true, Some(true)),
        link(1, 5, 1, false, Some(false)),
        link(1, 6, 1, true, None),
        link(2, 4, 2, false, Some(false)),
        link(3, 6, 1, true, None),
    ];
    assert_eq!(
        candidate_counts(&links, 4),
        [
            None,
            Some([4, 3, 3, 2]),
            Some([2, 0, 2, 0]),
            Some([1, 1, 0, 0])
        ]
    );
}

fn creature_types(held: &HandObject) -> Option<SubtypeSet> {
    let (types, subtypes) = printed_creature(held.card.index)?;
    (held.card.face == 0 && held.types == types).then_some(subtypes)
}

fn printed_creature(index: CardIndex) -> Option<(TypeSet, SubtypeSet)> {
    let def = card(index)?;
    let [face] = def.faces else { return None };
    if !def.is_fully_read()
        || !face.types.contains(TypeSet::CREATURE)
        || face.disguise.is_some()
        || face.prototype.is_some()
    {
        return None;
    }
    let subtypes = if def.keywords_for_face(0).contains(KeywordSet::CHANGELING) {
        SubtypeSet::ALL_CREATURE
    } else {
        SubtypeSet::from_slice(face.subtypes).intersection(SubtypeSet::ALL_CREATURE)
    };
    Some((face.types, subtypes))
}

// Never infer a stack value from mana paid or from an unresolved X.
fn fixed_mana_value(held: &HandObject) -> Option<u32> {
    let (types, mana) = printed_cost(held.card.index)?;
    (held.card.face == 0 && types == held.types && mana == held.mana_value).then_some(mana)
}

fn printed_cost(index: CardIndex) -> Option<(TypeSet, u32)> {
    let def = card(index)?;
    let [face] = def.faces else { return None };
    (def.is_fully_read()
        && (face.types.contains(TypeSet::CREATURE) || face.types == TypeSet::ARTIFACT)
        && face.prototype.is_none()
        && face.disguise.is_none()
        && face.morph.is_none()
        && face.megamorph.is_none()
        && face.morph_parts.is_empty()
        && !face.mana_cost.has_variable())
    .then(|| (face.types, face.mana_cost.cmc()))
}

fn counter_trigger(abilities: &[AbilityDef]) -> Option<&Trigger> {
    match abilities {
        [
            AbilityDef::Triggered {
                trigger,
                zone: TriggerZone::Battlefield,
                effects:
                    [
                        Effect::AddCounter {
                            kind: CounterKind::P1P1,
                            amount: Amount::Fixed(1),
                        },
                    ],
                targets: None,
                second_targets: None,
                third_targets: None,
                once_per_turn: false,
                condition: None,
                resolves_if_targets_illegal: false,
            },
        ] => Some(trigger),
        _ => None,
    }
}

// Keep unsupported trigger conditions distinct from known negatives.
fn entry_counter(abilities: &[AbilityDef], incoming: SubtypeSet) -> Option<bool> {
    if abilities.is_empty() {
        return Some(false);
    }
    match counter_trigger(abilities)? {
        Trigger::EntersBattlefield(Filter::And(
            [Filter::HasSubtype(kind), Filter::Another]
            | [Filter::Another, Filter::HasSubtype(kind)],
        )) if SubtypeSet::ALL_CREATURE.contains(*kind) => Some(incoming.contains(*kind)),
        _ => None,
    }
}

fn mana_cast_counter(abilities: &[AbilityDef], mana_value: Option<u32>) -> Option<bool> {
    let value = mana_value?;
    if abilities.is_empty() {
        return Some(false);
    }
    Some(value >= mana_threshold(abilities)?)
}

fn mana_threshold(abilities: &[AbilityDef]) -> Option<u32> {
    match counter_trigger(abilities)? {
        Trigger::SpellCast(Filter::And(
            [Filter::CmcAtLeast(min), Filter::ControlledByYou]
            | [Filter::ControlledByYou, Filter::CmcAtLeast(min)],
        )) => Some(*min),
        _ => None,
    }
}

#[test]
fn variable_costs_and_conditional_cast_triggers_stay_unknown() {
    use crate::matches::plan_probe::tests::opening_preset;
    use baylee_core::generated::index::{BRINEBORN_CUTTHROAT, LURKING_LIZARDS};
    use baylee_core::ids::PlayerId;
    let (_, preset) = opening_preset(&["60 Endless One".into()]);
    let game = baylee_gamehost::Session::new(&preset).unwrap();
    let view = game.observe_view(PlayerId::new(0));
    let held = &view.hand[0];
    assert!(creature_types(held).is_some());
    assert!(
        card(held.card.index).unwrap().faces[0]
            .mana_cost
            .has_variable()
    );
    assert_eq!(fixed_mana_value(held), None);
    let abilities = card(LURKING_LIZARDS).unwrap().abilities_for_face(0);
    assert_eq!(mana_cast_counter(abilities, None), None);
    assert_eq!(mana_cast_counter(abilities, Some(5)), Some(true));
    let conditional = card(BRINEBORN_CUTTHROAT).unwrap().abilities_for_face(0);
    assert_eq!(mana_cast_counter(conditional, Some(5)), None);
}

#[test]
fn unknown_trigger_is_distinct_from_a_known_miss() {
    use baylee_core::generated::index::ELVISH_VANGUARD;
    let abilities = card(ELVISH_VANGUARD).unwrap().abilities_for_face(0);
    let mut guarded = abilities[0];
    let AbilityDef::Triggered { once_per_turn, .. } = &mut guarded else {
        panic!("expected trigger")
    };
    *once_per_turn = true;
    assert_eq!(entry_counter(&[guarded], SubtypeSet::ALL_CREATURE), None);
    assert_eq!(entry_counter(&[], SubtypeSet::ALL_CREATURE), Some(false));
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Partner {
    shared_type: bool,
    entry_counter: Option<bool>,
    mana_cast_counter: Option<bool>,
    subtype_bonus: Option<bool>,
}

fn partner_abilities(obj: &PublicObject) -> Option<&'static [AbilityDef]> {
    let rules = obj.rules?;
    if Some(rules) != obj.card.map(Into::into)
        || obj.status.is_face_down()
        || obj.status.is_phased_out()
        || obj.status.has_no_abilities()
        || !obj.types.contains(TypeSet::CREATURE)
        || !obj.word_changes.is_empty()
        || !obj.ability_sources.is_empty()
        || !obj.grants.is_empty()
        || obj.granted_mana.is_some()
    {
        return None;
    }
    let def = card(rules.card)?;
    let face = usize::from(rules.face);
    def.faces.get(face)?;
    if !def.is_fully_read() {
        return None;
    }
    Some(def.abilities_for_face(face))
}

fn partner_features(
    obj: &PublicObject,
    incoming: Option<SubtypeSet>,
    mana: Option<u32>,
) -> Option<Partner> {
    let abilities = partner_abilities(obj)?;
    Some(Partner {
        shared_type: incoming.is_some_and(|types| obj.subtypes.intersects(types)),
        entry_counter: incoming.and_then(|types| entry_counter(abilities, types)),
        mana_cast_counter: mana_cast_counter(abilities, mana),
        subtype_bonus: incoming.and_then(|types| lord::bonus(abilities, types)),
    })
}

pub(in crate::matches::plan_probe) fn links(
    view: &PlayerView,
    pending: &Pending,
    state: &EncodedState4,
    menu: &EncodedCandidates4,
) -> Vec<Link> {
    links_for(view, pending, state, menu, Spells::Creatures)
}

/// Isolate fixed-cost, single-face artifacts from the creature experiment.
/// A creature that is also an artifact belongs only to the original sample.
pub(in crate::matches::plan_probe) fn artifact_mana_counts(
    view: &PlayerView,
    pending: &Pending,
    state: &EncodedState4,
    menu: &EncodedCandidates4,
) -> Vec<Option<[usize; 2]>> {
    let links = links_for(view, pending, state, menu, Spells::ArtifactsOnly);
    mana_cast_counts(&links, menu.candidates.len())
}

#[derive(Clone, Copy)]
enum Spells {
    Creatures,
    ArtifactsOnly,
}

fn aligned_spell(
    state: &EncodedState4,
    objects: &BTreeMap<u64, Option<super::Identity>>,
    menu: &EncodedCandidates4,
    index: usize,
    held: &HandObject,
) -> bool {
    let item = &menu.candidates[index];
    let Ok(row) = usize::try_from(item.entity_idx) else {
        return false;
    };
    state.find_entity(held.id) == Some(row)
        && item.card_id == held.card.index.get()
        && aligned_card(state, row, objects) == Some(held.card.index)
}

fn links_for(
    view: &PlayerView,
    pending: &Pending,
    state: &EncodedState4,
    menu: &EncodedCandidates4,
    spells: Spells,
) -> Vec<Link> {
    let Pending::Priority { legal, .. } = pending else {
        return vec![];
    };
    if pending.asked() != Some(view.seat) {
        return vec![];
    }
    let objects = visible(view);
    let board: BTreeMap<_, _> = view
        .battlefield
        .iter()
        .map(|o| (pack_object_id(o.id), o))
        .collect();
    let mut links = Vec::new();
    for (candidate, item) in menu.candidates.iter().enumerate() {
        let Some(PlayerAction::CastSpell { card }) = item.action else {
            continue;
        };
        let Some(held) = view.hand.iter().find(|c| c.id == card) else {
            continue;
        };
        let incoming = match spells {
            Spells::Creatures => {
                let Some(types) = creature_types(held) else {
                    continue;
                };
                Some(types)
            }
            Spells::ArtifactsOnly if held.types == TypeSet::ARTIFACT => None,
            Spells::ArtifactsOnly => continue,
        };
        if !legal.castable.contains(&card) || !aligned_spell(state, &objects, menu, candidate, held)
        {
            continue;
        }
        let mana = fixed_mana_value(held);
        for (partner, members) in state.entity_group_members.iter().enumerate() {
            if state.entity_zone_ids.get(partner) != Some(&(EntityZone4::Battlefield as u8))
                || aligned_card(state, partner, &objects).is_none()
            {
                continue;
            }
            let mut rows = members
                .iter()
                .map(|id| partner_features(board.get(id)?, incoming, mana));
            let Some(Some(pair)) = rows.next() else {
                continue;
            };
            if rows.all(|other| other == Some(pair)) {
                links.push(Link {
                    candidate,
                    partner,
                    copies: members.len(),
                    shared_type: pair.shared_type,
                    entry_counter: pair.entry_counter,
                    mana_cast_counter: pair.mana_cast_counter,
                    subtype_bonus: pair.subtype_bonus,
                });
            }
        }
    }
    links
}
