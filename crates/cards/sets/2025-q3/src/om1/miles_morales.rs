//! Miles Morales // Ultimate Spider-Man — {1}{G} — Legendary Creature — Human Citizen Hero // Legendary Creature — Spider Human Hero
//! Oracle: When Miles Morales enters, put a +1/+1 counter on each of up to two target creatures.
//! Oracle: {3}{R}{G}{W}: Transform Miles Morales. Activate only as a sorcery.
//! Oracle: First strike, haste
//! Oracle: Camouflage — {2}: Put a +1/+1 counter on Ultimate Spider-Man. He gains hexproof and becomes colorless until end of turn.
//! Oracle: Whenever you attack, double the number of each kind of counter on each Spider and legendary creature you control.
//! Set: SPM #108 — Marvel's Spider-Man | Scryfall ID: 9f8b4d9b-208a-4673-a617-5e3edd069c33 | Oracle ID: be48c721-bdc6-4f2c-96d6-82d934b31615
//! Face: Miles Morales — {1}{G} — Legendary Creature — Human Citizen Hero
//! Face: Ultimate Spider-Man — {3}{R}{G}{W} — Legendary Creature — Spider Human Hero
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "Each Spider and legendary creature you control".
static SPIDERS_AND_LEGENDS: Filter = Filter::And(&[
    Filter::ControlledByYou,
    Filter::Or(&[
        Filter::HasSubtype(subtypes::creature::SPIDER),
        Filter::LEGENDARY_CREATURE,
    ]),
]);

card!(
    index = index::MILES_MORALES,
    oracle_id = "be48c721-bdc6-4f2c-96d6-82d934b31615",
    scryfall_id = "9f8b4d9b-208a-4673-a617-5e3edd069c33",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Red, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Miles Morales",
            mana_cost = mana!("{1}{G}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[
                subtypes::creature::HUMAN,
                subtypes::creature::CITIZEN,
                subtypes::creature::HERO
            ],
            power = Some(1),
            toughness = Some(2),
            abilities = &[
                triggered!(
                    Trigger::ETB,
                    &[Effect::AddCounter {
                        kind: CounterKind::P1P1,
                        amount: Amount::Fixed(1)
                    }],
                    targets = Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 2))
                ),
                activated!(
                    cost!("{3}{R}{G}{W}"),
                    &[Effect::TransformSource],
                    timing = ActivationTiming::SorcerySpeed
                )
            ]
        ),
        face!(
            name = "Ultimate Spider-Man",
            mana_cost = mana!("{3}{R}{G}{W}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[
                subtypes::creature::SPIDER,
                subtypes::creature::HUMAN,
                subtypes::creature::HERO
            ],
            power = Some(4),
            toughness = Some(3),
            keywords = KeywordSet::FIRST_STRIKE.union(KeywordSet::HASTE),
            abilities = &[
                activated!(
                    cost!("{2}"),
                    &[
                        Effect::AddCounterSource {
                            kind: CounterKind::P1P1,
                            amount: Amount::Fixed(1)
                        },
                        Effect::ModifySource {
                            modifier: Modifier::AddKeyword(KeywordSet::HEXPROOF),
                            duration: Duration::UntilEndOfTurn
                        },
                        Effect::ModifySource {
                            modifier: Modifier::SetColor(ColorSet::EMPTY),
                            duration: Duration::UntilEndOfTurn
                        }
                    ]
                ),
                triggered!(
                    Trigger::OneOrMoreAttack(&Filter::YOUR_CREATURE),
                    &[Effect::ForEachMatching {
                        filter: &SPIDERS_AND_LEGENDS,
                        effects: &[Effect::MultiplyCounters {
                            subject: CounterSubject::EventObject,
                            kind: None,
                            factor: 2
                        }]
                    }]
                )
            ]
        )
    ],
);
