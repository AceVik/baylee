//! Sphinx's Decree — {1}{W} — Sorcery
//! Oracle: Each opponent can't cast instant or sorcery spells during that player's next turn.
//! Set: RIX #24 — Rivals of Ixalan | Scryfall ID: 5058a729-9739-4548-b420-deebbc0950b7 | Oracle ID: 7d615b37-8dc6-4142-bf9a-9815dd99025a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SPHINX_S_DECREE,
    oracle_id = "7d615b37-8dc6-4142-bf9a-9815dd99025a",
    scryfall_id = "5058a729-9739-4548-b420-deebbc0950b7",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sphinx's Decree",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::continuous(
        &Filter::Any,
        Modifier::PlayersCantCast {
            who: PlayerRel::ActivePlayer,
            filter: &Filter::INSTANT_OR_SORCERY
        },
        Duration::DuringNextTurnOf(PlayerRel::EachOpponent)
    )]),],
);
