//! Gigantoplasm — {3}{U} — Creature — Shapeshifter
//! Oracle: You may have this creature enter as a copy of any creature on the battlefield, except it has "{X}: This creature has base power and toughness X/X."
//! Set: C15 #11 — Commander 2015 | Scryfall ID: 27163b43-61e2-495c-b544-55c349eba99c | Oracle ID: 52fdfe4b-10a7-421d-80ea-f6c39013062b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "{X}: This creature has base power and toughness X/X."
static RESIZE: AbilityDef = activated!(
    cost!("{X}"),
    &[Effect::SetPTFilter {
        filter: &Filter::This,
        power: Amount::X,
        toughness: Amount::X,
        duration: Duration::Indefinitely
    }]
);

card!(
    index = index::GIGANTOPLASM,
    oracle_id = "52fdfe4b-10a7-421d-80ea-f6c39013062b",
    scryfall_id = "27163b43-61e2-495c-b544-55c349eba99c",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Gigantoplasm",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SHAPESHIFTER],
        power = Some(0),
        toughness = Some(0),
    ),],
    abilities = &[AbilityDef::CopyOnEnter {
        target: TargetSpec::Object(&Filter::CREATURE),
        mods: &[CopyMod::GrantAbility(&RESIZE)]
    },],
);
