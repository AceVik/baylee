//! Boarded Window before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

card!(
    index = index::BOARDED_WINDOW,
    oracle_id = "3e159175-78e5-40df-8fe9-e694938e7222",
    scryfall_id = "21827378-cd7b-4be7-9a1f-bbe82885496d",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Boarded Window",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttackingYou]),
            Modifier::ModifyPT(-1, 0)
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::EachPlayer
            },
            &[Effect::ExileSource],
            condition = Some(Condition::AmountCompare {
                left: &Amount::LifeLostThisTurn(PlayerRel::You),
                op: AmountCmp::AtLeast,
                right: &Amount::Fixed(4)
            })
        ),
    ],
);
