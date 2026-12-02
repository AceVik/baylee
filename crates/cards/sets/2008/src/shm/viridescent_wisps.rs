//! Viridescent Wisps — {G} — Instant
//! Oracle: Target creature becomes green and gets +1/+0 until end of turn.
//! Oracle: Draw a card.
//! Set: SHM #132 — Shadowmoor | Scryfall ID: 6c33871f-0e6a-4616-b484-e79b1945255f | Oracle ID: 3003e19e-ae60-4e10-b688-d0cac2a63cb2
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::VIRIDESCENT_WISPS,
    oracle_id = "3003e19e-ae60-4e10-b688-d0cac2a63cb2",
    scryfall_id = "6c33871f-0e6a-4616-b484-e79b1945255f",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Viridescent Wisps",
        mana_cost = mana!("{G}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::continuous(
                &Filter::This,
                Modifier::SetColor(ColorSet::from_slice(&[Color::Green])),
                Duration::UntilEndOfTurn
            ),
            Effect::PumpTarget {
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            },
            Effect::draw(1),
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
