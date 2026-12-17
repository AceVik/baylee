//! Heirloom Mirror // Inherited Fiend as rules revision 2 holds it: its +1/+1
//! counter line followed the ability's target instead of going on the card
//! itself. The reader has written the source since Nurturing Pixie's rule
//! (06.12.2026); this file was not regenerated until the full run of
//! 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision 3)`). A verbatim
//! copy of the definition from before the fix, so a record from before it
//! replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNT1: Filter = Filter::And(&[Filter::This, Filter::CountersAtLeast(counters::RITUAL, 3)]);

card!(
    index = index::HEIRLOOM_MIRROR,
    oracle_id = "b33390dd-f2f8-4059-83a9-45c0edccd5e4",
    scryfall_id = "e6dd05f0-a3c0-4bd6-a1d1-a74540623093",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[
        face!(
            name = "Heirloom Mirror",
            mana_cost = mana!("{1}{B}"),
            types = TypeSet::ARTIFACT,
            abilities = &[activated!(
                cost!("{1}", TapSelf, PayLife(1), Discard(&Filter::Any)),
                &[
                    Effect::draw(1),
                    Effect::Mill {
                        amount: Amount::Fixed(1),
                        target: PlayerRel::You
                    },
                    Effect::AddCounter {
                        kind: counters::RITUAL,
                        amount: Amount::Fixed(1)
                    },
                    Effect::IfCondition {
                        condition: Condition::AmountAtLeast(
                            Amount::CountOf {
                                filter: &COUNT1,
                                zone: ZoneSel::Battlefield
                            },
                            1
                        ),
                        then: &[
                            Effect::RemoveAllCountersSelf {
                                kind: counters::RITUAL
                            },
                            Effect::TransformSource
                        ],
                        otherwise: &[]
                    }
                ],
                timing = ActivationTiming::SorcerySpeed
            ),],
        ),
        face!(
            name = "Inherited Fiend",
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::DEMON],
            power = Some(4),
            toughness = Some(4),
            color_indicator = ColorSet::from_slice(&[Color::Black]),
            keywords = KeywordSet::FLYING,
            abilities = &[activated!(
                cost!("{2}{B}"),
                &[
                    Effect::exile(TargetSpec::CardInGraveyard(
                        &Filter::CREATURE,
                        PlayerRel::EachPlayer
                    )),
                    Effect::AddCounter {
                        kind: CounterKind::P1P1,
                        amount: Amount::Fixed(1)
                    }
                ],
                target = Some(TargetSpec::CardInGraveyard(
                    &Filter::CREATURE,
                    PlayerRel::EachPlayer
                ))
            ),],
            castable_from_hand = false,
        ),
    ],
);
