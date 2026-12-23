//! Creepy Doll — {5} — Artifact Creature — Construct
//! Oracle: Indestructible
//! Oracle: Whenever this creature deals combat damage to a creature, flip a coin. If you win the flip, destroy that creature.
//! Set: ISD #220 — Innistrad | Scryfall ID: 762a598b-8753-47ec-9dd6-2c3d8882fda6 | Oracle ID: f9c8f9e1-a3a8-47f7-8d29-f954d14ad37b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CREEPY_DOLL,
    oracle_id = "f9c8f9e1-a3a8-47f7-8d29-f954d14ad37b",
    scryfall_id = "762a598b-8753-47ec-9dd6-2c3d8882fda6",
    coverage = Coverage::Implemented,
    keywords = KeywordSet::INDESTRUCTIBLE,
    faces = &[face!(
        name = "Creepy Doll",
        mana_cost = mana!("{5}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::CONSTRUCT],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::DealsCombatDamageToCreature(&Filter::This),
        &[Effect::FlipCoin {
            won: &[Effect::destroy(TargetSpec::EventObject)],
            lost: &[]
        }]
    ),],
);
