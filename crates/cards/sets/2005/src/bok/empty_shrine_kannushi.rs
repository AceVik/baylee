//! Empty-Shrine Kannushi — {W} — Creature — Human Cleric
//! Oracle: This creature has protection from each color among permanents you control.
//! Set: BOK #2 — Betrayers of Kamigawa | Scryfall ID: 86c2e405-afe2-4de2-9e45-c5f357d788ac | Oracle ID: 39a32629-8b05-4539-9ce7-1a6e467d0064
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static OF_YOUR_COLORS: Filter = Filter::Or(&[
    // A colored permanent of yours has one of those colors itself.
    Filter::And(&[
        Filter::ControlledByYou,
        Filter::InZone(ZoneRef::Battlefield),
        Filter::Not(&Filter::IsColorless),
    ]),
    Filter::SharesAColorWith(&Filter::ControlledByYou),
]);

card!(
    index = index::EMPTY_SHRINE_KANNUSHI,
    oracle_id = "39a32629-8b05-4539-9ce7-1a6e467d0064",
    scryfall_id = "86c2e405-afe2-4de2-9e45-c5f357d788ac",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Empty-Shrine Kannushi",
        mana_cost = mana!("{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CLERIC],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[static_ability!(
        Filter::This,
        Modifier::ProtectionFrom(&OF_YOUR_COLORS)
    ),],
);
