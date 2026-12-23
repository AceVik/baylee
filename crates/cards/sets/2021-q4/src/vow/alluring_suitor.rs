//! Alluring Suitor // Deadly Dancer — {2}{R} — Creature — Vampire // Creature — Vampire
//! Oracle: When you attack with exactly two creatures, transform this creature.
//! Oracle: Trample
//! Oracle: When this creature transforms into Deadly Dancer, add {R}{R}. Until end of turn, you don't lose this mana as steps and phases end.
//! Oracle: {R}{R}: This creature and another target creature each get +1/+0 until end of turn.
//! Set: VOW #141 — Innistrad: Crimson Vow | Scryfall ID: 397ffd01-c090-4233-9f5a-5f765886d498 | Oracle ID: e98e8129-3e0e-45cc-b00c-1387cc592023
//! Face: Alluring Suitor — {2}{R} — Creature — Vampire
//! Face: Deadly Dancer — Creature — Vampire
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ALLURING_SUITOR,
    oracle_id = "e98e8129-3e0e-45cc-b00c-1387cc592023",
    scryfall_id = "397ffd01-c090-4233-9f5a-5f765886d498",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Alluring Suitor",
            mana_cost = mana!("{2}{R}"),
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::VAMPIRE],
            power = Some(2),
            toughness = Some(3),
            abilities = &[triggered!(
                Trigger::AttackWithExactly(2),
                &[Effect::TransformSource]
            ),],
        ),
        face!(
            name = "Deadly Dancer",
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::VAMPIRE],
            power = Some(3),
            toughness = Some(3),
            keywords = KeywordSet::TRAMPLE,
            abilities = &[
                triggered!(
                    Trigger::TransformsIntoThis,
                    &[Effect::mana(ManaColor::Red, 2).mana_until_end_of_turn()]
                ),
                activated!(
                    cost!("{R}{R}"),
                    &[
                        Effect::PumpFilter {
                            filter: &Filter::This,
                            controlled_by: None,
                            power: Amount::Fixed(1),
                            toughness: Amount::Fixed(0),
                            keywords: KeywordSet::EMPTY,
                            duration: Duration::UntilEndOfTurn
                        },
                        Effect::PumpTarget {
                            power: Amount::Fixed(1),
                            toughness: Amount::Fixed(0),
                            keywords: KeywordSet::EMPTY,
                            duration: Duration::UntilEndOfTurn
                        }
                    ],
                    target = Some(TargetSpec::Object(&Filter::ANOTHER_CREATURE))
                ),
            ],
            color_indicator = ColorSet::from_slice(&[Color::Red]),
            castable_from_hand = false,
        ),
    ],
);
