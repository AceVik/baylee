//! Quakebringer before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByYou,
    Filter::HasSubtype(subtypes::creature::GIANT),
]);

card!(
    index = index::QUAKEBRINGER,
    oracle_id = "bbe41a21-f8ad-4e5c-88d8-2a41dfd32d13",
    scryfall_id = "c5bbffb9-1f1c-40e5-97f4-29bf1fc68625",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Quakebringer",
        mana_cost = mana!("{3}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::GIANT, subtypes::creature::BERSERKER],
        power = Some(5),
        toughness = Some(4),
        foretell = Some(mana!("{2}{R}{R}")),
    ),],
    abilities = &[
        static_ability!(
            Filter::Any,
            Modifier::PlayersCantGainLife(PlayerRel::EachOpponent)
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::DealDamage {
                amount: Amount::Fixed(2),
                target: TargetSpec::Player(PlayerRel::Opponent)
            }]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::DealDamage {
                amount: Amount::Fixed(2),
                target: TargetSpec::Player(PlayerRel::Opponent)
            }],
            zone = TriggerZone::Graveyard,
            condition = Some(Condition::ControlCount(&CHECK1, 1))
        ),
    ],
);
