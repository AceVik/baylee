//! Wall of Shards — {1}{W} — Snow Creature — Wall
//! Oracle: Defender, flying
//! Oracle: Cumulative upkeep—An opponent gains 1 life. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Set: CSP #23 — Coldsnap | Scryfall ID: 884ee8d8-4c0d-4e44-8321-bccd18195693 | Oracle ID: 8fab68ad-169d-46d3-93c4-5bdee4eea2ce
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::WALL_OF_SHARDS,
    oracle_id = "8fab68ad-169d-46d3-93c4-5bdee4eea2ce",
    scryfall_id = "884ee8d8-4c0d-4e44-8321-bccd18195693",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::DEFENDER.union(KeywordSet::FLYING),
    faces = &[face!(
        name = "Wall of Shards",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::SNOW,
        subtypes = &[subtypes::creature::WALL],
        power = Some(1),
        toughness = Some(8),
    ),],
    abilities = &[
        // Each life may go to another opponent, so each is chosen for itself.
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[
                Effect::AddCounter {
                    kind: counters::AGE,
                    amount: Amount::Fixed(1)
                },
                Effect::ChooseOne {
                    choices: &[
                        Effect::Repeat {
                            times: Amount::CountersOnSource(counters::AGE),
                            effects: &[Effect::ChoosePlayerEx {
                                chooser: PlayerRel::You,
                                filter: PlayerFilter::Among(PlayerRel::EachOpponent),
                                random: false,
                                remember: false,
                                if_none: &[],
                                then: &[Effect::GainLifeFor {
                                    amount: Amount::Fixed(1),
                                    who: PlayerRel::Chosen
                                }]
                            }]
                        },
                        Effect::SacrificeSelf
                    ]
                }
            ],
            condition = Some(Condition::SourceMatches(&Filter::InZone(
                ZoneRef::Battlefield
            )))
        ),
    ],
);
