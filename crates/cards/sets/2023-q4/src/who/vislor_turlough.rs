//! Vislor Turlough — {3}{B} — Legendary Creature — Rogue
//! Oracle: Deal with the Black Guardian — When Vislor Turlough enters, you may have an opponent gain control of it. If you do, it's goaded for as long as they control it.
//! Oracle: At the beginning of your end step, draw a card, then you lose life equal to the number of cards in your hand.
//! Oracle: Doctor's companion (You can have two commanders if the other is the Doctor.)
//! Set: WHO #74 — Doctor Who | Scryfall ID: f25ec946-036b-480a-bab6-c4102e5c31db | Oracle ID: cdf5c31c-c324-471f-b6d7-06a06e91daa3
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::VISLOR_TURLOUGH,
    oracle_id = "cdf5c31c-c324-471f-b6d7-06a06e91daa3",
    scryfall_id = "f25ec946-036b-480a-bab6-c4102e5c31db",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    partner = PartnerKind::DoctorsCompanion,
    faces = &[face!(
        name = "Vislor Turlough",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ROGUE],
        power = Some(2),
        toughness = Some(5),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::MayDo {
                effects: &[Effect::ChoosePlayerEx {
                    chooser: PlayerRel::You,
                    filter: PlayerFilter::Among(PlayerRel::EachOpponent),
                    random: false,
                    remember: false,
                    if_none: &[],
                    then: &[
                        Effect::GainControlEx {
                            target: TargetSpec::ThisObject,
                            to: PlayerRel::Chosen,
                            duration: Duration::Permanent,
                            untap: false,
                            haste_until_eot: false
                        },
                        Effect::IfCondition {
                            condition: Condition::SourceMatches(&Filter::Not(
                                &Filter::ControlledByYou
                            )),
                            then: &[Effect::ModifySource {
                                modifier: Modifier::Goaded,
                                duration: Duration::WhileControllerStays
                            }],
                            otherwise: &[]
                        },
                    ]
                }]
            }]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::You
            },
            &[
                Effect::draw(1),
                Effect::LoseLife {
                    amount: Amount::HandSize {
                        who: PlayerRel::You
                    },
                    target: PlayerRel::You
                },
            ]
        ),
    ],
);
