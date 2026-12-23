//! Earnest Fellowship — {1}{W} — Enchantment
//! Oracle: Each creature has protection from each of its colors.
//! Set: ODY #21 — Odyssey | Scryfall ID: 66392169-5c6f-46bf-b0df-5670e40aecd9 | Oracle ID: 26f87a39-29ed-4649-b5d8-204f6a40a41d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::EARNEST_FELLOWSHIP,
    oracle_id = "26f87a39-29ed-4649-b5d8-204f6a40a41d",
    scryfall_id = "66392169-5c6f-46bf-b0df-5670e40aecd9",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Earnest Fellowship",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[static_ability!(
        Filter::CREATURE,
        Modifier::ProtectionBy(ProtectionBy::ItsOwn(&Filter::SharesColorWithSource))
    ),],
);
