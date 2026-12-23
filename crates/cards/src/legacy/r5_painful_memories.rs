//! Painful Memories as rules revision 5 holds it: played in part, with a
//! printed sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`).
//! A verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::PAINFUL_MEMORIES,
    oracle_id = "27a3faa1-4f1a-4581-9e19-9265faa9c10b",
    scryfall_id = "bdec2ddc-3a91-4872-b4c0-e75af6cbb184",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Partial(
        "looks at target opponent's hand; choosing a card from it and putting it on top of that player's library is not in the DSL (PutFromHandOnTop is the caster's own hand), so no card moves"
    ),
    faces = &[face!(
        name = "Painful Memories",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::LookAtChosenHand],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent)),
    )],
);
