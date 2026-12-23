//! Haunting Misery as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::HAUNTING_MISERY,
    oracle_id = "8db6651b-c368-46fd-b9c2-69a4d6562246",
    scryfall_id = "939b83ba-8ba8-4b98-8a13-a037ba7805e9",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Partial(
        "only X = 1: exiles one creature card from your graveyard as an additional cost and deals 1 damage to the target; choosing X (exile X creature cards, X damage) needs an additional cost whose count is announced without {X} in the mana cost, which the DSL cannot say"
    ),
    faces = &[face!(
        name = "Haunting Misery",
        mana_cost = mana!("{1}{B}{B}"),
        types = TypeSet::SORCERY,
        mandatory_additional_costs = &[CostPart::ExileFromGraveyard(&Filter::CREATURE)],
    ),],
    abilities = &[spell!(
        &[Effect::DealDamage {
            amount: Amount::Fixed(1),
            target: TargetSpec::PlayerOrObject(&Filter::PLANESWALKER)
        }],
        targets = Some(TargetReq::one(TargetSpec::PlayerOrObject(
            &Filter::PLANESWALKER
        )))
    ),],
);
