//! Codespell Cleric — {W} — Creature — Human Cleric
//! Oracle: Vigilance
//! Oracle: When this creature enters, if it was the second spell you cast this turn, put a +1/+1 counter on target creature.
//! Set: KHM #7 — Kaldheim | Scryfall ID: 1316a74e-da55-4668-87f2-98389a90a2a4 | Oracle ID: 4388af80-118f-4bf4-8fd7-e68c58398ee8
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CAST_SECOND: Filter = Filter::Is(Trait::SpellOfTurn {
    n: 2,
    by_anyone: false,
});

card!(
    index = index::CODESPELL_CLERIC,
    oracle_id = "4388af80-118f-4bf4-8fd7-e68c58398ee8",
    scryfall_id = "1316a74e-da55-4668-87f2-98389a90a2a4",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::VIGILANCE,
    faces = &[face!(
        name = "Codespell Cleric",
        mana_cost = mana!("{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CLERIC],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1)
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        condition = Some(Condition::SourceMatches(&CAST_SECOND))
    ),],
);
