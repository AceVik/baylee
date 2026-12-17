//! Smokebraider as rules revision 2 holds it: the definition the reader wrote
//! before reader rules this file had not been regenerated through, until the
//! full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision 3)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SPEND1: Filter = Filter::HasSubtype(subtypes::creature::ELEMENTAL);

card!(
    index = index::SMOKEBRAIDER,
    oracle_id = "e970f2df-90cb-45b8-8ae5-71b762908925",
    scryfall_id = "d5975979-12ca-4cb5-9897-71a683104eda",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Smokebraider",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL, subtypes::creature::SHAMAN],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[mana_ability!(&[Effect::mana_combination(
        ALL_MANA_COLORS,
        Amount::Fixed(2)
    )
    .restricted_for(&SPEND1, SpendRider::None, ManaUse::SpellsOrAbilities)]),],
);
