//! Crimson Wisps — {R} — Instant
//! Oracle: Target creature becomes red and gains haste until end of turn. (It can attack and {T} this turn.)
//! Oracle: Draw a card.
//! Set: J25 #533 — Foundations Jumpstart | Scryfall ID: 1e32a5c0-7ad3-453e-8980-7c8e607f47ee | Oracle ID: e699d140-eb13-4f15-aecb-85c76e8b1b14
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::CRIMSON_WISPS,
    oracle_id = "e699d140-eb13-4f15-aecb-85c76e8b1b14",
    scryfall_id = "1e32a5c0-7ad3-453e-8980-7c8e607f47ee",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Crimson Wisps",
        mana_cost = mana!("{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::continuous(
                &Filter::This,
                Modifier::SetColor(ColorSet::from_slice(&[Color::Red])),
                Duration::UntilEndOfTurn
            ),
            Effect::PumpTarget {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::HASTE,
                duration: Duration::UntilEndOfTurn
            },
            Effect::draw(1),
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
