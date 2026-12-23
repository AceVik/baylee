//! Mitotic Manipulation — {1}{U}{U} — Sorcery
//! Oracle: Look at the top seven cards of your library. You may put one of those cards onto the battlefield if it has the same name as a permanent. Put the rest on the bottom of your library in any order.
//! Set: MBS #27 — Mirrodin Besieged | Scryfall ID: 2abd4521-62c8-4b2f-a406-a8ddfa8f475a | Oracle ID: 69cc006d-172f-4e4c-bb75-10d772b061b1
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::MITOTIC_MANIPULATION,
    oracle_id = "69cc006d-172f-4e4c-bb75-10d772b061b1",
    scryfall_id = "2abd4521-62c8-4b2f-a406-a8ddfa8f475a",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mitotic Manipulation",
        mana_cost = mana!("{1}{U}{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::PeekAndReveal {
        library: PlayerRel::You,
        count: Amount::Fixed(7),
        reveal_all: false,
        reveal_chosen: false,
        filter: &Filter::SharesNameWithAnotherPermanent,
        min_pick: 0,
        max_pick: 1,
        picked: PeekPickDest::Battlefield { tapped: false },
        rest: PeekRestDest::BottomOfLibrary { random: false },
        if_picked: &[]
    }]),],
);
