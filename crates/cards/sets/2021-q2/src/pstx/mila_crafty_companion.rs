//! Mila, Crafty Companion // Lukka, Wayward Bonder — {1}{W}{W} — Legendary Creature — Fox // Legendary Planeswalker — Lukka
//! Oracle: Whenever an opponent attacks one or more planeswalkers you control, put a loyalty counter on each planeswalker you control.
//! Oracle: Whenever a permanent you control becomes the target of a spell or ability an opponent controls, you may draw a card.
//! Oracle: +1: You may discard a card. If you do, draw a card. If a creature card was discarded this way, draw two cards instead.
//! Oracle: −2: Return target creature card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of your next upkeep.
//! Oracle: −7: You get an emblem with "Whenever a creature you control enters, it deals damage equal to its power to any target."
//! Set: STX #153 — Strixhaven: School of Mages | Scryfall ID: 8e4e0f81-f92b-4a3a-bb29-adcc3de211b4 | Oracle ID: ee524e82-35c4-4cae-b65e-3e147eac2927
//! Face: Mila, Crafty Companion — {1}{W}{W} — Legendary Creature — Fox
//! Face: Lukka, Wayward Bonder — {4}{R}{R} — Legendary Planeswalker — Lukka
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_PLANESWALKERS: Filter = Filter::And(&[Filter::PLANESWALKER, Filter::ControlledByYou]);

card!(
    index = index::MILA_CRAFTY_COMPANION,
    oracle_id = "ee524e82-35c4-4cae-b65e-3e147eac2927",
    scryfall_id = "8e4e0f81-f92b-4a3a-bb29-adcc3de211b4",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Mila, Crafty Companion",
            mana_cost = mana!("{1}{W}{W}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::FOX],
            power = Some(2),
            toughness = Some(3),
            abilities = &[
                triggered!(
                    Trigger::AttackersDeclaredAgainst {
                        attacker: PlayerRel::Opponent,
                        attacked: AttackedTargetKind::YourPlaneswalker
                    },
                    &[Effect::AddCounterFilter {
                        filter: &YOUR_PLANESWALKERS,
                        kind: CounterKind::Loyalty,
                        amount: Amount::Fixed(1)
                    }]
                ),
                triggered!(
                    Trigger::BecomesTargetEx {
                        target: Some(&Filter::ControlledByYou),
                        you: false,
                        any_player: false,
                        source: TargetSourceKind::SpellOrAbility,
                        source_controller: Some(PlayerRel::Opponent),
                        first_time_each_turn: false
                    },
                    &[Effect::MayDo {
                        effects: &[Effect::draw(1)]
                    }]
                ),
            ],
        ),
        face!(
            name = "Lukka, Wayward Bonder",
            mana_cost = mana!("{4}{R}{R}"),
            types = TypeSet::PLANESWALKER,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::planeswalker::LUKKA],
            loyalty = Some(5),
            abilities = &[
                loyalty!(
                    1,
                    &[Effect::MayDo {
                        effects: &[Effect::CaptureAffected {
                            first: &[Effect::DiscardCount {
                                who: PlayerRel::You,
                                count: Amount::Fixed(1)
                            }],
                            then: &[Effect::IfCondition {
                                condition: Condition::RememberedMatches(&Filter::CREATURE),
                                then: &[Effect::draw(2)],
                                otherwise: &[Effect::IfCondition {
                                    condition: Condition::AmountAtLeast(Amount::RememberedCount, 1),
                                    then: &[Effect::draw(1)],
                                    otherwise: &[]
                                }]
                            }]
                        }]
                    }]
                ),
                loyalty!(
                    -2,
                    &[Effect::CaptureAffected {
                        first: &[Effect::GraveyardToBattlefield {
                            target: TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You),
                            owner_control: false,
                            counters: None
                        }],
                        then: &[Effect::ForEachRemembered {
                            filter: &Filter::Any,
                            effects: &[
                                Effect::ModifyEvent {
                                    modifier: Modifier::AddKeyword(KeywordSet::HASTE),
                                    duration: Duration::Indefinitely
                                },
                                Effect::RegisterDelayedTrigger {
                                    when: DelayedTriggerWhen::AtStep {
                                        step: DelayedStep::Upkeep,
                                        whose: Some(PlayerRel::You),
                                        this_turn_only: false,
                                        recurring: false
                                    },
                                    condition: None,
                                    targets: None,
                                    remember: TriggerRemember::EventObject,
                                    effects: &[Effect::exile(TargetSpec::EventObject)]
                                },
                            ]
                        }]
                    }],
                    targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
                        &Filter::CREATURE,
                        PlayerRel::You
                    )))
                ),
                loyalty!(
                    -7,
                    &[Effect::CreateEmblem {
                        abilities: &[triggered!(
                            Trigger::EntersBattlefield(&Filter::YOUR_CREATURE),
                            &[Effect::EventObjectDealsDamageEqualToPower {
                                target: TargetSpec::AnyTarget
                            }],
                            targets = Some(TargetReq::one(TargetSpec::AnyTarget))
                        )]
                    }]
                ),
            ],
        ),
    ],
);
