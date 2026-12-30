//! Origin of the Hidden Ones before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::ASSASSIN),
    Filter::ControlledByYou,
]);

card!(
    index = index::ORIGIN_OF_THE_HIDDEN_ONES,
    oracle_id = "9c8f1abb-bd08-41e0-91ed-56ff25d7f9f2",
    scryfall_id = "14da80cd-d0b8-4094-bfe7-28811d655f8b",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Origin of the Hidden Ones",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        chapter!(
            1,
            &[Effect::DealDamage {
                amount: Amount::Fixed(4),
                target: TargetSpec::AnyTarget
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyTarget))
        ),
        chapter!(
            2,
            &[Effect::CreateTokenN {
                token: &generated_tokens::ASSASSIN_1_1_BLACK_MENACE,
                amount: Amount::Fixed(2)
            }]
        ),
        chapter!(
            3,
            &[Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::OnTrigger {
                    trigger: &Trigger::Attacks(&TRIGGER1),
                    watch: TriggerRemember::None,
                    duration: DelayedDuration::ThisTurn
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::None,
                effects: &[Effect::CreateTokenAttacking {
                    token: &generated_tokens::ASSASSIN_1_1_BLACK_MENACE,
                    amount: Amount::Fixed(1),
                    sacrifice_at_next_end_step: false
                }]
            }]
        ),
    ],
);
