//! Sensei Golden-Tail — {1}{W} — Legendary Creature — Fox Samurai
//! Oracle: Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
//! Oracle: {1}{W}, {T}: Put a training counter on target creature. That creature gains bushido 1 and becomes a Samurai in addition to its other creature types. Activate only as a sorcery.
//! Set: CHK #44 — Champions of Kamigawa | Scryfall ID: b93dd897-3fb5-48b1-bdff-9383ce1feb21 | Oracle ID: 63305fd4-068f-498b-a01e-0b375c592797
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SENSEI_GOLDEN_TAIL,
    oracle_id = "63305fd4-068f-498b-a01e-0b375c592797",
    scryfall_id = "b93dd897-3fb5-48b1-bdff-9383ce1feb21",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sensei Golden-Tail",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::FOX, subtypes::creature::SAMURAI],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[
        // Bushido 1 (CR 702.45a).
        triggered!(
            Trigger::BlocksOrBecomesBlockedByOneOrMore(&Filter::CREATURE),
            &[Effect::PumpFilter {
                filter: &Filter::This,
                controlled_by: None,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }]
        ),
        activated!(
            cost!("{1}{W}", TapSelf),
            &[
                Effect::AddCounter {
                    kind: counters::TRAINING,
                    amount: Amount::Fixed(1)
                },
                Effect::ModifyTargets {
                    modifier: Modifier::GrantTriggered {
                        trigger: Trigger::BlocksOrBecomesBlockedByOneOrMore(&Filter::CREATURE),
                        effects: &[Effect::PumpFilter {
                            filter: &Filter::This,
                            controlled_by: None,
                            power: Amount::Fixed(1),
                            toughness: Amount::Fixed(1),
                            keywords: KeywordSet::EMPTY,
                            duration: Duration::UntilEndOfTurn
                        }],
                        target: None
                    },
                    duration: Duration::Indefinitely
                },
                Effect::ModifyTargets {
                    modifier: Modifier::AddSubtype(subtypes::creature::SAMURAI),
                    duration: Duration::Indefinitely
                }
            ],
            target = Some(TargetSpec::Object(&Filter::CREATURE)),
            timing = ActivationTiming::SorcerySpeed
        ),
    ],
);
