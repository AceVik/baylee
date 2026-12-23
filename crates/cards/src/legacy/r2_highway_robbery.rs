//! Highway Robbery as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::HIGHWAY_ROBBERY,
    oracle_id = "df020a47-1784-479b-9882-be77b7f30950",
    scryfall_id = "31a88429-9204-4a23-a7a8-babbd6bab79f",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Highway Robbery",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::SORCERY,
        plot = Some(mana!("{1}{R}")),
    ),],
    abilities = &[spell!(&[Effect::ChooseOne {
        choices: &[
            Effect::PlayerMayPayCostThen {
                player: PlayerRel::You,
                cost: &CostPart::Discard(&Filter::Any),
                effect: &Effect::draw(2)
            },
            Effect::PlayerMayPayCostThen {
                player: PlayerRel::You,
                cost: &CostPart::Sacrifice(&Filter::YOUR_LAND),
                effect: &Effect::draw(2)
            }
        ]
    }]),],
);
