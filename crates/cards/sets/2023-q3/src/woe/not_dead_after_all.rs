//! Not Dead After All — {B} — Instant
//! Oracle: Until end of turn, target creature you control gains "When this creature dies, return it to the battlefield tapped under its owner's control, then create a Wicked Role token attached to it." (Enchanted creature gets +1/+1. When this token is put into a graveyard, each opponent loses 1 life.)
//! Set: WOE #101 — Wilds of Eldraine | Scryfall ID: d01a2b68-efe6-4027-846d-db7b19d9eef6 | Oracle ID: 380c367f-73ea-485f-a37b-5af0ba160893
// GENERATED STUB — implement abilities + tests, see docs/card-dsl.md.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::NOT_DEAD_AFTER_ALL,
    oracle_id = "380c367f-73ea-485f-a37b-5af0ba160893",
    scryfall_id = "d01a2b68-efe6-4027-846d-db7b19d9eef6",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Not Dead After All",
        mana_cost = mana!("{B}"),
        types = TypeSet::INSTANT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
