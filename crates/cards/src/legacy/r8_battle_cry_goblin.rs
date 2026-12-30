//! Battle Cry Goblin before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PUMP_ALL1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::GOBLIN),
    Filter::ControlledByYou,
]);

card!(
    index = index::BATTLE_CRY_GOBLIN,
    oracle_id = "e74c4001-d958-4d2b-b57d-c3601f01580c",
    scryfall_id = "ba41ec1b-e631-4882-b897-df26e26ada04",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Battle Cry Goblin",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::GOBLIN],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        activated!(
            cost!("{1}{R}"),
            &[Effect::PumpFilter {
                filter: &PUMP_ALL1,
                controlled_by: None,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::HASTE,
                duration: Duration::UntilEndOfTurn
            }]
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::CreateTokenAttacking {
                token: &generated_tokens::GOBLIN_1_1_RED,
                amount: Amount::Fixed(1),
                sacrifice_at_next_end_step: false
            }],
            condition = Some(Condition::TriggerOnly(&Condition::AmountAtLeast(
                Amount::TotalPowerAmong(&Filter::ATTACKING_CREATURE),
                6
            )))
        ),
    ],
);
