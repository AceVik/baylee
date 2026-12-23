//! Masako the Humorless — {2}{W} — Legendary Creature — Human Advisor
//! Oracle: Flash
//! Oracle: Tapped creatures you control can block as though they were untapped.
//! Set: CHK #33 — Champions of Kamigawa | Scryfall ID: d6b2507f-4035-47d5-8295-0a3773f187fb | Oracle ID: bb9e77c0-eb94-4bba-9b71-1935be280b75
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MASAKO_THE_HUMORLESS,
    oracle_id = "bb9e77c0-eb94-4bba-9b71-1935be280b75",
    scryfall_id = "d6b2507f-4035-47d5-8295-0a3773f187fb",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLASH,
    faces = &[face!(
        name = "Masako the Humorless",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ADVISOR],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[static_ability!(
        Filter::And(&[Filter::YOUR_CREATURE, Filter::Tapped]),
        Modifier::Rule(StaticRule::InCombat(CombatRule::BlocksWhileTapped))
    ),],
);
