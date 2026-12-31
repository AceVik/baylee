//! Take Out the Trash before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::RACCOON),
    Filter::ControlledByYou,
]);

card!(
    index = index::TAKE_OUT_THE_TRASH,
    oracle_id = "e07700e7-218a-45a3-9ee4-de2cc25cdc02",
    scryfall_id = "7a1c6f00-af4c-4d35-b682-6c0e759df9a5",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Take Out the Trash",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::DealDamage {
                amount: Amount::Fixed(3),
                target: TargetSpec::Object(&Filter::CREATURE_OR_PLANESWALKER)
            },
            Effect::PlayerMayPayCostThen {
                player: PlayerRel::You,
                cost: &CostPart::Discard(&Filter::Any),
                effect: &Effect::IfCondition {
                    condition: Condition::ControlCount(&CHECK1, 1),
                    then: &[Effect::draw(1)],
                    otherwise: &[]
                }
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(
            &Filter::CREATURE_OR_PLANESWALKER
        )))
    ),],
);
