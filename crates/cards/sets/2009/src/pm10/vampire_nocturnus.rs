//! Vampire Nocturnus — {1}{B}{B}{B} — Creature — Vampire
//! Oracle: Play with the top card of your library revealed.
//! Oracle: As long as the top card of your library is black, this creature and other Vampire creatures you control get +2/+1 and have flying.
//! Set: M13 #113 — Magic 2013 | Scryfall ID: 8daccbbb-6600-4467-810f-277f01a11771 | Oracle ID: 2109c49e-dc81-4a10-8265-3cf8c90db523
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BLACK_ON_TOP: Filter = Filter::HasColor(ColorSet::of(Color::Black));
/// "This creature and other Vampire creatures you control."
const THE_VAMPIRES: Filter = Filter::Or(&[
    Filter::This,
    Filter::And(&[
        Filter::YOUR_CREATURE,
        Filter::HasSubtype(subtypes::creature::VAMPIRE),
    ]),
]);

card!(
    index = index::VAMPIRE_NOCTURNUS,
    oracle_id = "2109c49e-dc81-4a10-8265-3cf8c90db523",
    scryfall_id = "8daccbbb-6600-4467-810f-277f01a11771",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Vampire Nocturnus",
        mana_cost = mana!("{1}{B}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::VAMPIRE],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(Filter::Any, Modifier::RevealLibraryTop),
        static_ability!(
            THE_VAMPIRES,
            Modifier::ModifyPT(2, 1),
            condition = Some(Condition::TopCardOfYourLibrary(&BLACK_ON_TOP))
        ),
        static_ability!(
            THE_VAMPIRES,
            Modifier::AddKeyword(KeywordSet::FLYING),
            condition = Some(Condition::TopCardOfYourLibrary(&BLACK_ON_TOP))
        ),
    ],
);
