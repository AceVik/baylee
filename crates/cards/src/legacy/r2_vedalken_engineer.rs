//! Vedalken Engineer as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::VEDALKEN_ENGINEER,
    oracle_id = "b36accb4-cde6-4b1d-b549-8c975cfa999d",
    scryfall_id = "2c3bbbe9-91a3-4da5-a1b4-6aed4bd684de",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Vedalken Engineer",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::VEDALKEN, subtypes::creature::ARTIFICER],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[mana_ability!(&[Effect::mana_choice_dynamic(
        ALL_MANA_COLORS,
        Amount::Fixed(2)
    )
    .restricted_for(
        &Filter::ARTIFACT,
        SpendRider::None,
        ManaUse::SpellsOrAbilities
    )]),],
);
