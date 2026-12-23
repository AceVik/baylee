//! Forging the Anchor as rules revision 5 holds it: it revealed every card its
//! player only looks at. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FORGING_THE_ANCHOR,
    oracle_id = "17c5b5c9-5c58-46dc-b0a7-a635b9997bb8",
    scryfall_id = "057f6add-1f1d-4cce-9c9d-5e59fb74d78e",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Forging the Anchor",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::PeekAndReveal {
        library: PlayerRel::You,
        count: Amount::Fixed(5),
        reveal_all: true,
        reveal_chosen: false,
        filter: &Filter::ARTIFACT,
        min_pick: 0,
        max_pick: u8::MAX,
        picked: PeekPickDest::Hand,
        rest: PeekRestDest::BottomOfLibrary { random: true },
        if_picked: &[]
    }]),],
);
