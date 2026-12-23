//! Desert Warfare — {3}{G} — Enchantment
//! Oracle: Whenever you sacrifice a Desert and whenever a Desert card is put into your graveyard from your hand or library, put that card onto the battlefield under your control at the beginning of your next end step.
//! Oracle: At the beginning of combat on your turn, if you control five or more Deserts, create that many 1/1 red, green, and white Sand Warrior creature tokens. They gain haste.
//! Set: M3C #64 — Modern Horizons 3 Commander | Scryfall ID: bc7778d4-f1b6-4295-adb9-78ba7c185e9d | Oracle ID: de301ef8-8ba0-423d-9117-a8492a58d01b
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static DESERTS: Filter = Filter::HasSubtype(subtypes::land::DESERT);
static YOUR_DESERT_CARD: Filter = Filter::And(&[DESERTS, Filter::OwnedByYou]);

card!(
    index = index::DESERT_WARFARE,
    oracle_id = "de301ef8-8ba0-423d-9117-a8492a58d01b",
    scryfall_id = "bc7778d4-f1b6-4295-adb9-78ba7c185e9d",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Desert Warfare",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::AnyOf(&[
                Trigger::Sacrificed {
                    who: PlayerRel::You,
                    filter: &DESERTS
                },
                Trigger::PutIntoGraveyard {
                    origin: Some(ZoneRef::Hand),
                    filter: &YOUR_DESERT_CARD
                },
                Trigger::PutIntoGraveyard {
                    origin: Some(ZoneRef::Library),
                    filter: &YOUR_DESERT_CARD
                },
            ]),
            &[Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::EndStep,
                    whose: Some(PlayerRel::You),
                    this_turn_only: false,
                    recurring: false
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::EventObject,
                effects: &[Effect::reanimate(TargetSpec::EventObject)]
            }]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::CombatBegin,
                whose: PlayerRel::You
            },
            &[Effect::CaptureAffected {
                first: &[Effect::CreateTokenN {
                    token: &generated_tokens::SAND_WARRIOR_1_1_WHITE_RED_GREEN,
                    amount: Amount::ControlledCount {
                        who: PlayerRel::You,
                        filter: &DESERTS
                    }
                }],
                then: &[Effect::ModifyFilter {
                    filter: &Filter::IsRemembered,
                    controlled_by: None,
                    modifier: Modifier::AddKeyword(KeywordSet::HASTE),
                    duration: Duration::Indefinitely
                }]
            }],
            condition = Some(Condition::AmountAtLeast(
                Amount::ControlledCount {
                    who: PlayerRel::You,
                    filter: &DESERTS
                },
                5
            ))
        ),
    ],
);
