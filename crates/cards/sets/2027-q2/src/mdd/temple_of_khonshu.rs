//! Temple of Khonshu — (no cost) — Land
//! Oracle: This land enters tapped unless you control a Dimension.
//! Oracle: {T}: Add {W} or {B}.
//! Set: MDD #288 — Marvel: Darkhold Destiny | Scryfall ID: 2369ddb5-fa0b-46a0-a393-f213ec86818d | Oracle ID: 34916c4b-fc1b-4864-bb3f-968977fd533d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_DIMENSION: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::enchantment::DIMENSION),
    Filter::ControlledByYou,
]);

card!(
    index = index::TEMPLE_OF_KHONSHU,
    oracle_id = "34916c4b-fc1b-4864-bb3f-968977fd533d",
    scryfall_id = "2369ddb5-fa0b-46a0-a393-f213ec86818d",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Temple of Khonshu",
        types = TypeSet::LAND,
        enter_modifiers = &[EnterModifier::TappedUnless(&YOUR_DIMENSION)]
    )],
    abilities = &[mana_ability!(&[Effect::mana_choice(&[
        ManaColor::White,
        ManaColor::Black
    ])])],
);
