//! Plague Nurse — {3}{G} — Creature — Phyrexian Cleric
//! Oracle: Toxic 2
//! Oracle: {2}{G}: Each other creature you control with toxic gains toxic 1 until end of turn. Activate only once each turn. (A player dealt combat damage by a creature with toxic also gets poison counters equal to that creature's total toxic value.)
//! Set: ONE #179 — Phyrexia: All Will Be One | Scryfall ID: 5e7eef9e-68ae-4743-ad89-64f6fafbe365 | Oracle ID: af7abd22-3134-4872-bbe2-0ad84742d9e5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PATIENTS: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::Not(&Filter::This),
    Filter::HasToxic,
]);

card!(
    index = index::PLAGUE_NURSE,
    oracle_id = "af7abd22-3134-4872-bbe2-0ad84742d9e5",
    scryfall_id = "5e7eef9e-68ae-4743-ad89-64f6fafbe365",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Plague Nurse",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::PHYREXIAN, subtypes::creature::CLERIC],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[
        AbilityDef::Toxic { poison: 2 },
        activated!(
            cost!("{2}{G}"),
            &[Effect::continuous(
                &PATIENTS,
                Modifier::GrantToxic(1),
                Duration::UntilEndOfTurn
            )],
            limit = ActivationLimit::PerTurn(1)
        ),
    ],
);
