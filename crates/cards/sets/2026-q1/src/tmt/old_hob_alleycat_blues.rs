//! Old Hob, Alleycat Blues — {4}{R} — Legendary Creature — Cat Mutant Rebel
//! Oracle: At the beginning of combat on your turn, create a 2/2 red Mutant creature token. It gains haste until end of turn. Destroy it at the beginning of the next end step.
//! Oracle: {1}{W}: Target attacking creature token gains indestructible until end of turn.
//! Set: TMT #99 — Teenage Mutant Ninja Turtles | Scryfall ID: 1515eed9-3b21-42f0-ab57-de5df19317af | Oracle ID: e88b1520-aa9a-41ee-9036-4d4bebd1a0c0
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ATTACKING_CREATURE_TOKEN: Filter =
    Filter::And(&[Filter::CREATURE, Filter::Attacking, Filter::IsToken]);

card!(
    index = index::OLD_HOB_ALLEYCAT_BLUES,
    oracle_id = "e88b1520-aa9a-41ee-9036-4d4bebd1a0c0",
    scryfall_id = "1515eed9-3b21-42f0-ab57-de5df19317af",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Old Hob, Alleycat Blues",
        mana_cost = mana!("{4}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::CAT,
            subtypes::creature::MUTANT,
            subtypes::creature::REBEL
        ],
        power = Some(4),
        toughness = Some(4)
    )],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::CombatBegin,
                whose: PlayerRel::You
            },
            &[
                Effect::CreateTokenModified {
                    token: &generated_tokens::MUTANT_2_2_RED,
                    amount: Amount::Fixed(1),
                    tapped: false,
                    haste: true
                },
                Effect::RegisterDelayedTrigger {
                    when: DelayedTriggerWhen::AtStep {
                        step: DelayedStep::EndStep,
                        whose: None,
                        this_turn_only: false,
                        recurring: false
                    },
                    condition: None,
                    targets: None,
                    remember: TriggerRemember::EachCreatedToken,
                    effects: &[Effect::destroy(TargetSpec::EventObject)]
                }
            ]
        ),
        activated!(
            cost!("{1}{W}"),
            &[Effect::ModifyTargets {
                modifier: Modifier::AddKeyword(KeywordSet::INDESTRUCTIBLE),
                duration: Duration::UntilEndOfTurn
            }],
            target = Some(TargetSpec::Object(&ATTACKING_CREATURE_TOKEN))
        )
    ],
);
