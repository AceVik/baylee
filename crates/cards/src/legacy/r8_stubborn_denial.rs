//! Stubborn Denial before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

static CHECK1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByYou,
    Filter::PowerAtLeast(4),
]);

card!(
    index = index::STUBBORN_DENIAL,
    oracle_id = "3adc3af3-5086-4d61-b38c-c1dddeaeebe6",
    scryfall_id = "6f8626c4-306f-4e9d-8840-2bb73fe87e87",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Stubborn Denial",
        mana_cost = mana!("{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::PlayerMayPayOr {
                player: PlayerRel::ControllerOfTarget,
                mana: Amount::Fixed(1),
                effect: &Effect::IfCondition {
                    condition: Condition::ControlCountAtMost(&CHECK1, 0),
                    then: &[Effect::CounterTargetSpell],
                    otherwise: &[]
                }
            },
            Effect::IfCondition {
                condition: Condition::ControlCount(&CHECK1, 1),
                then: &[Effect::CounterTargetSpell],
                otherwise: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::NONCREATURE)))
    ),],
);
