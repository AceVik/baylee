//! Treacherous Greed as rules revision 8 holds it: The creature received damage
//! this turn instead of dealing it. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static COST1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::DealtDamageThisTurn,
    Filter::ControlledByYou,
]);

card!(
    index = index::TREACHEROUS_GREED,
    oracle_id = "5483f787-7aca-4efe-a39a-ea29f8c07f0d",
    scryfall_id = "e4b9260b-0993-42c5-9bcf-87ab394d51db",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Treacherous Greed",
        mana_cost = mana!("{1}{W}{B}"),
        types = TypeSet::INSTANT,
        mandatory_additional_costs = &[CostPart::Sacrifice(&COST1)],
    ),],
    abilities = &[spell!(&[
        Effect::draw(3),
        Effect::LoseLife {
            amount: Amount::Fixed(3),
            target: PlayerRel::Opponent
        },
        Effect::gain_life(3)
    ]),],
);
