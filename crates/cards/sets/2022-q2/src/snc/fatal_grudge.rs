//! Fatal Grudge — {B}{R} — Sorcery
//! Oracle: As an additional cost to cast this spell, sacrifice a nonland permanent.
//! Oracle: Each opponent chooses a permanent they control that shares a card type with the sacrificed permanent and sacrifices it.
//! Oracle: Draw a card.
//! Set: SNC #187 — Streets of New Capenna | Scryfall ID: ec7de8d6-edad-4845-9868-781351480258 | Oracle ID: 37114872-9804-4ee8-a443-21ea6eaddb0c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static GIVEN_UP: Filter = Filter::And(&[Filter::NONLAND, Filter::ControlledByYou]);
static OF_ITS_TYPE: Filter = Filter::Shares(Shared::CardType, SharedWith::PaidForCost);

card!(
    index = index::FATAL_GRUDGE,
    oracle_id = "37114872-9804-4ee8-a443-21ea6eaddb0c",
    scryfall_id = "ec7de8d6-edad-4845-9868-781351480258",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fatal Grudge",
        mana_cost = mana!("{B}{R}"),
        types = TypeSet::SORCERY,
        mandatory_additional_costs = &[CostPart::Sacrifice(&GIVEN_UP)],
    ),],
    abilities = &[spell!(&[
        Effect::SacrificeFilter {
            who: PlayerRel::EachOpponent,
            filter: &OF_ITS_TYPE
        },
        Effect::draw(1)
    ]),],
);
