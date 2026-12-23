//! Shadowheart, Dark Justiciar — {3}{B} — Legendary Creature — Human Elf Cleric
//! Oracle: {1}{B}, {T}, Sacrifice another creature: Draw X cards, where X is that creature's power.
//! Oracle: Choose a Background (You can have a Background as a second commander.)
//! Set: CLB #146 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: 13a0913d-776b-4ef8-adef-8861349df2b5 | Oracle ID: 180919a5-67b2-473a-9b90-a828bdc2477c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANOTHER_OF_YOURS: Filter =
    Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou]);

card!(
    index = index::SHADOWHEART_DARK_JUSTICIAR,
    oracle_id = "180919a5-67b2-473a-9b90-a828bdc2477c",
    scryfall_id = "13a0913d-776b-4ef8-adef-8861349df2b5",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    partner = PartnerKind::ChooseABackground,
    partner = PartnerKind::ChooseABackground,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Shadowheart, Dark Justiciar",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::ELF,
            subtypes::creature::CLERIC
        ],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[activated!(
        cost!("{1}{B}", TapSelf, Sacrifice(&ANOTHER_OF_YOURS)),
        &[Effect::DrawCards {
            amount: Amount::SacrificedPower
        }]
    ),],
);
