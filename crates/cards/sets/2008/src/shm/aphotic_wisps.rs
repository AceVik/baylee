//! Aphotic Wisps — {B} — Instant
//! Oracle: Target creature becomes black and gains fear until end of turn. (It can't be blocked except by artifact creatures and/or black creatures.)
//! Oracle: Draw a card.
//! Set: SHM #55 — Shadowmoor | Scryfall ID: 52fd47e7-02c5-4f91-bb3b-697c4c53232a | Oracle ID: db951ec2-d751-479d-af1f-885d3cf50027
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::APHOTIC_WISPS,
    oracle_id = "db951ec2-d751-479d-af1f-885d3cf50027",
    scryfall_id = "52fd47e7-02c5-4f91-bb3b-697c4c53232a",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Aphotic Wisps",
        mana_cost = mana!("{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::continuous(
                &Filter::This,
                Modifier::SetColor(ColorSet::from_slice(&[Color::Black])),
                Duration::UntilEndOfTurn
            ),
            Effect::PumpTarget {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::FEAR,
                duration: Duration::UntilEndOfTurn
            },
            Effect::draw(1),
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
