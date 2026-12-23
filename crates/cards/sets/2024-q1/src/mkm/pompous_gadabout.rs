//! Pompous Gadabout — {2}{G} — Creature — Human Citizen
//! Oracle: During your turn, this creature has hexproof.
//! Oracle: This creature can't be blocked by creatures that don't have a name.
//! Set: MKM #171 — Murders at Karlov Manor | Scryfall ID: 6d803b93-c1df-4a02-9dbb-d347c841d4d7 | Oracle ID: 0361b9b7-9097-4aae-aa06-c63a5fb47a76
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static NAMELESS: Filter = Filter::Is(Trait::Nameless);

card!(
    index = index::POMPOUS_GADABOUT,
    oracle_id = "0361b9b7-9097-4aae-aa06-c63a5fb47a76",
    scryfall_id = "6d803b93-c1df-4a02-9dbb-d347c841d4d7",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Pompous Gadabout",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CITIZEN],
        power = Some(4),
        toughness = Some(2),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::HEXPROOF),
            condition = Some(Condition::YourTurn)
        ),
        static_ability!(Filter::This, Modifier::CantBeBlockedBy(&NAMELESS)),
    ],
);
