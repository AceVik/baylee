//! Mindculling before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

card!(
    index = index::MINDCULLING,
    oracle_id = "955a7f4d-7100-4d8b-818c-be8651d0ebe6",
    scryfall_id = "6faf4372-6fb5-48aa-9b94-b0e77c867116",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mindculling",
        mana_cost = mana!("{5}{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::DiscardForPlayers {
                who: PlayerRel::Chosen,
                count: 2
            },
            Effect::draw(2)
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);
