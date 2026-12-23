//! Zilortha, Strength Incarnate — {3}{R}{G} — Legendary Creature — Dinosaur
//! Oracle: Trample
//! Oracle: Lethal damage dealt to creatures you control is determined by their power rather than their toughness.
//! Set: CMM #366 — Commander Masters | Scryfall ID: 84e4e130-df21-4491-97c3-1b643d7e57ef | Oracle ID: 2dba8d8d-891e-482e-8014-879f701d0619
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ZILORTHA_STRENGTH_INCARNATE,
    oracle_id = "2dba8d8d-891e-482e-8014-879f701d0619",
    scryfall_id = "84e4e130-df21-4491-97c3-1b643d7e57ef",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    keywords = KeywordSet::TRAMPLE,
    faces = &[face!(
        name = "Zilortha, Strength Incarnate",
        mana_cost = mana!("{3}{R}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::DINOSAUR],
        power = Some(7),
        toughness = Some(3),
    ),],
    abilities = &[static_ability!(
        Filter::YOUR_CREATURE,
        Modifier::Rule(StaticRule::Damage(DamageRule::LethalByPower))
    ),],
);
