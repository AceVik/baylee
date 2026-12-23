//! Sheltering Ancient — {1}{G} — Creature — Treefolk
//! Oracle: Trample
//! Oracle: Cumulative upkeep—Put a +1/+1 counter on a creature an opponent controls. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Set: CSP #121 — Coldsnap | Scryfall ID: d16535ae-6e03-4992-9459-d31626a3222e | Oracle ID: 4554ce06-4992-4689-8a40-558a1545b968
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SHELTERING_ANCIENT,
    oracle_id = "4554ce06-4992-4689-8a40-558a1545b968",
    scryfall_id = "d16535ae-6e03-4992-9459-d31626a3222e",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::TRAMPLE,
    faces = &[face!(
        name = "Sheltering Ancient",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::TREEFOLK],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        // Each counter may go on another creature, so each is chosen for itself.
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
                Effect::IfCondition {
                    condition: Condition::BattlefieldCount(&Filter::OPPONENT_CREATURE, 1),
                    then: &[Effect::ChooseOne {
                        choices: &[
                            Effect::Repeat {
                                times: Amount::CountersOnSource(counters::AGE),
                                effects: &[Effect::CaptureAffected {
                                    first: &[Effect::ChooseCardEx {
                                        chooser: PlayerRel::You,
                                        zone: ChooseZone::Battlefield,
                                        filter: &Filter::OPPONENT_CREATURE,
                                        min: 1,
                                        max: Amount::Fixed(1),
                                        reveal_chosen: false,
                                        movement: ChooseMove::None,
                                        not_chosen_movement: ChooseMove::None,
                                        then: &[],
                                        for_unchosen: &[]
                                    }],
                                    then: &[Effect::AddCounterFilter {
                                        filter: &Filter::IsRemembered,
                                        kind: CounterKind::P1P1,
                                        amount: Amount::Fixed(1)
                                    }]
                                }]
                            },
                            Effect::SacrificeSelf
                        ]
                    }],
                    otherwise: &[Effect::SacrificeSelf]
                }
            ],
            condition = Some(Condition::SourceMatches(&Filter::InZone(
                ZoneRef::Battlefield
            )))
        ),
    ],
);
