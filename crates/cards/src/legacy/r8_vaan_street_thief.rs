//! Vaan, Street Thief before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::HasSubtype(subtypes::creature::SCOUT),
        Filter::ControlledByYou,
    ]),
    Filter::And(&[
        Filter::HasSubtype(subtypes::creature::PIRATE),
        Filter::ControlledByYou,
    ]),
    Filter::And(&[
        Filter::HasSubtype(subtypes::creature::ROGUE),
        Filter::ControlledByYou,
    ]),
]);

static TRIGGER2: Filter = Filter::And(&[Filter::Not(&Filter::OwnedByYou), Filter::ControlledByYou]);

static COUNTERS3: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::HasSubtype(subtypes::creature::SCOUT),
        Filter::ControlledByYou,
    ]),
    Filter::And(&[
        Filter::HasSubtype(subtypes::creature::PIRATE),
        Filter::ControlledByYou,
    ]),
    Filter::And(&[
        Filter::HasSubtype(subtypes::creature::ROGUE),
        Filter::ControlledByYou,
    ]),
]);

card!(
    index = index::VAAN_STREET_THIEF,
    oracle_id = "24fd1f47-bb15-45c6-a7b1-ba8eb3bb8b1d",
    scryfall_id = "50e1ec29-9de3-4f1b-b818-057e030d475b",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Vaan, Street Thief",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SCOUT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::OneOrMoreDealCombatDamageToPlayer(&TRIGGER1),
            &[Effect::CaptureAffected {
                first: &[Effect::ExileTop {
                    who: PlayerRel::DamagedPlayer,
                    count: Amount::Fixed(1)
                }],
                then: &[
                    Effect::ForEachRemembered {
                        filter: &Filter::Any,
                        effects: &[Effect::Play {
                            source: PlaySource::Subject(TargetSpec::EventObject),
                            filter: &Filter::Any,
                            controller: PlayerRel::You,
                            count: PlayCount::One,
                            cost: PlayCostMode::Normal,
                            cast_only: true,
                            copy: false,
                            exile_instead_of_graveyard: false,
                            optional: true
                        }]
                    },
                    Effect::IfCondition {
                        condition: Condition::AmountCompare {
                            left: &Amount::CountOf {
                                filter: &Filter::IsRemembered,
                                zone: ZoneSel::ExileAll
                            },
                            op: AmountCmp::AtLeast,
                            right: &Amount::Fixed(1)
                        },
                        then: &[Effect::CreateToken {
                            token: &generated_tokens::TREASURE
                        }],
                        otherwise: &[]
                    }
                ]
            }]
        ),
        triggered!(
            Trigger::SpellCast(&TRIGGER2),
            &[Effect::AddCounterFilter {
                filter: &COUNTERS3,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }]
        ),
    ],
);
