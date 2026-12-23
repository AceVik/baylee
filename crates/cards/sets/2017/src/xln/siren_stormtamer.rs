//! Siren Stormtamer — {U} — Creature — Siren Pirate Wizard
//! Oracle: Flying
//! Oracle: {U}, Sacrifice this creature: Counter target spell or ability that targets you or a creature you control.
//! Set: LCC #171 — The Lost Caverns of Ixalan Commander | Scryfall ID: 073c301e-5bb6-49fa-bf61-2f662030540f | Oracle ID: 59c7496b-19a2-478b-b28f-6f153c2458ae
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "That targets you or a creature you control".
static AIMED_AT_YOU: Filter = Filter::Or(&[
    Filter::TargetsYou,
    Filter::TargetsYouControl(&Filter::CREATURE),
]);

card!(
    index = index::SIREN_STORMTAMER,
    oracle_id = "59c7496b-19a2-478b-b28f-6f153c2458ae",
    scryfall_id = "073c301e-5bb6-49fa-bf61-2f662030540f",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Siren Stormtamer",
        mana_cost = mana!("{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::SIREN,
            subtypes::creature::PIRATE,
            subtypes::creature::WIZARD
        ],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        cost!("{U}", SacrificeSelf),
        &[Effect::CounterTargetSpellOrAbility],
        target = Some(TargetSpec::SpellOrAbility(&AIMED_AT_YOU))
    ),],
);
