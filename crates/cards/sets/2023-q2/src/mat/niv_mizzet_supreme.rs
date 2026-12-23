//! Niv-Mizzet, Supreme — {W}{U}{B}{R}{G} — Legendary Creature — Dragon Avatar
//! Oracle: Flying, hexproof from monocolored
//! Oracle: Each instant and sorcery card in your graveyard that's exactly two colors has jump-start. (You may cast that card from your graveyard by discarding a card in addition to paying its other costs. Then exile it.)
//! Set: MAT #40 — March of the Machine: The Aftermath | Scryfall ID: da1ff886-d3c8-43e5-8bf0-ba4f0b259781 | Oracle ID: 4c3a865a-88b1-43e0-b326-17c45670da54
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

const fn any_of(colors: &[Color]) -> Filter {
    Filter::HasColor(ColorSet::from_slice(colors))
}

/// Exactly two colors: one of the ten pairs and none of the other three.
const TWO_COLORS: Filter = Filter::Or(&[
    Filter::And(&[
        WHITE,
        BLUE,
        Filter::Not(&any_of(&[Color::Black, Color::Red, Color::Green])),
    ]),
    Filter::And(&[
        WHITE,
        BLACK,
        Filter::Not(&any_of(&[Color::Blue, Color::Red, Color::Green])),
    ]),
    Filter::And(&[
        WHITE,
        RED,
        Filter::Not(&any_of(&[Color::Blue, Color::Black, Color::Green])),
    ]),
    Filter::And(&[
        WHITE,
        GREEN,
        Filter::Not(&any_of(&[Color::Blue, Color::Black, Color::Red])),
    ]),
    Filter::And(&[
        BLUE,
        BLACK,
        Filter::Not(&any_of(&[Color::White, Color::Red, Color::Green])),
    ]),
    Filter::And(&[
        BLUE,
        RED,
        Filter::Not(&any_of(&[Color::White, Color::Black, Color::Green])),
    ]),
    Filter::And(&[
        BLUE,
        GREEN,
        Filter::Not(&any_of(&[Color::White, Color::Black, Color::Red])),
    ]),
    Filter::And(&[
        BLACK,
        RED,
        Filter::Not(&any_of(&[Color::White, Color::Blue, Color::Green])),
    ]),
    Filter::And(&[
        BLACK,
        GREEN,
        Filter::Not(&any_of(&[Color::White, Color::Blue, Color::Red])),
    ]),
    Filter::And(&[
        RED,
        GREEN,
        Filter::Not(&any_of(&[Color::White, Color::Blue, Color::Black])),
    ]),
]);

const WHITE: Filter = any_of(&[Color::White]);
const BLUE: Filter = any_of(&[Color::Blue]);
const BLACK: Filter = any_of(&[Color::Black]);
const RED: Filter = any_of(&[Color::Red]);
const GREEN: Filter = any_of(&[Color::Green]);

card!(
    index = index::NIV_MIZZET_SUPREME,
    oracle_id = "4c3a865a-88b1-43e0-b326-17c45670da54",
    scryfall_id = "da1ff886-d3c8-43e5-8bf0-ba4f0b259781",
    color_identity = ColorSet::from_slice(&[
        Color::Black,
        Color::Green,
        Color::Red,
        Color::Blue,
        Color::White
    ]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Niv-Mizzet, Supreme",
        mana_cost = mana!("{W}{U}{B}{R}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::DRAGON, subtypes::creature::AVATAR],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        static_ability!(Filter::This, Modifier::HexproofFrom(&Filter::Monocolored)),
        static_ability!(
            Filter::And(&[Filter::INSTANT_OR_SORCERY, TWO_COLORS, Filter::OwnedByYou]),
            Modifier::GrantsJumpStart
        ),
    ],
);
