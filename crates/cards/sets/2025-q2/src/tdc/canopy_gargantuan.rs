//! Canopy Gargantuan — {5}{G}{G} — Creature — Dragon
//! Oracle: Flying, ward {2}
//! Oracle: At the beginning of your upkeep, put a number of +1/+1 counters on each other creature you control equal to that creature's toughness.
//! Set: TDC #45 — Tarkir: Dragonstorm Commander | Scryfall ID: 87736547-7534-4f0a-86e0-be9b0428be1e | Oracle ID: ec1e69b1-f664-494b-8da2-c7199872b08b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CANOPY_GARGANTUAN,
    oracle_id = "ec1e69b1-f664-494b-8da2-c7199872b08b",
    scryfall_id = "87736547-7534-4f0a-86e0-be9b0428be1e",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Canopy Gargantuan",
        mana_cost = mana!("{5}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DRAGON],
        power = Some(7),
        toughness = Some(7),
    ),],
    abilities = &[
        AbilityDef::Ward { mana: 2 },
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::PutCountersByOwnNumber {
                on: CountersOn::Each(&Filter::ANOTHER_CREATURE_YOU_CONTROL),
                kind: CounterKind::P1P1,
                number: OwnNumber::Toughness
            }]
        ),
    ],
);
