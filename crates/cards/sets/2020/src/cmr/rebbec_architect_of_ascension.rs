//! Rebbec, Architect of Ascension — {3}{W} — Legendary Creature — Human Artificer
//! Oracle: Artifacts you control have protection from each mana value among artifacts you control.
//! Oracle: Partner (You can have two commanders if both have partner.)
//! Set: CMR #42 — Commander Legends | Scryfall ID: 46975250-950f-4f5d-a7c5-f61aec8e40ad | Oracle ID: ccad9b56-3c31-445f-8b78-b5bbdb3d077a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::REBBEC_ARCHITECT_OF_ASCENSION,
    oracle_id = "ccad9b56-3c31-445f-8b78-b5bbdb3d077a",
    scryfall_id = "46975250-950f-4f5d-a7c5-f61aec8e40ad",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    partner = PartnerKind::Partner,
    faces = &[face!(
        name = "Rebbec, Architect of Ascension",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ARTIFICER],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[static_ability!(
        Filter::And(&[Filter::ARTIFACT, Filter::ControlledByYou]),
        Modifier::ProtectionBy(ProtectionBy::ManaValuesAmong(&Filter::And(&[
            Filter::ARTIFACT,
            Filter::ControlledByYou
        ])))
    ),],
);
