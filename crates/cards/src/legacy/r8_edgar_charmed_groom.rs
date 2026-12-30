//! Edgar, Charmed Groom // Edgar Markov's Coffin before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::EDGAR_CHARMED_GROOM,
    oracle_id = "96cb97ca-4ce0-4d33-86fb-4db4ce1956be",
    scryfall_id = "63ba8eef-b834-4031-b0a1-0f8505d53813",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[
        face!(
            name = "Edgar, Charmed Groom",
            mana_cost = mana!("{2}{W}{B}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::VAMPIRE, subtypes::creature::NOBLE],
            power = Some(4),
            toughness = Some(4),
            abilities = &[
                static_ability!(
                    Filter::And(&[
                        Filter::CREATURE,
                        Filter::HasSubtype(subtypes::creature::VAMPIRE),
                        Filter::Another,
                        Filter::ControlledByYou
                    ]),
                    Modifier::ModifyPT(1, 1)
                ),
                triggered!(
                    Trigger::Dies(&Filter::This),
                    &[Effect::MoveAndModify {
                        subject: MoveSubject::Target(TargetSpec::EventObject),
                        expected_origin: Some(ZoneRef::Graveyard),
                        blink: false,
                        owner_control: true,
                        tapped: false,
                        face: Some(1),
                        counters: None,
                        modifiers: &[],
                        duration: Duration::Indefinitely,
                        attach_source: false,
                        when_source_leaves: None
                    }]
                ),
            ],
        ),
        face!(
            name = "Edgar Markov's Coffin",
            types = TypeSet::ARTIFACT,
            supertypes = SupertypeSet::LEGENDARY,
            color_indicator = ColorSet::from_slice(&[Color::Black, Color::White]),
            abilities = &[triggered!(
                Trigger::StepBegin {
                    step: StepKind::Upkeep,
                    whose: PlayerRel::You
                },
                &[
                    Effect::CreateToken {
                        token: &generated_tokens::VAMPIRE_1_1_WHITE_BLACK_LIFELINK
                    },
                    Effect::AddCounter {
                        kind: counters::BLOODLINE,
                        amount: Amount::Fixed(1)
                    },
                    Effect::IfCondition {
                        condition: Condition::CountersOnSelf(counters::BLOODLINE, 3),
                        then: &[Effect::RemoveAllCountersSelf {
                            kind: counters::BLOODLINE
                        }],
                        otherwise: &[]
                    },
                    Effect::IfCondition {
                        condition: Condition::AmountCompare {
                            left: &Amount::ThisWay(ThisWay::CountersRemoved(counters::BLOODLINE)),
                            op: AmountCmp::AtLeast,
                            right: &Amount::Fixed(3)
                        },
                        then: &[Effect::TransformSource],
                        otherwise: &[]
                    }
                ]
            ),],
            castable_from_hand = false,
        ),
    ],
);
