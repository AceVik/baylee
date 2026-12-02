//! Niveous Wisps — {W} — Instant
//! Oracle: Target creature becomes white until end of turn. Tap that creature.
//! Oracle: Draw a card.
//! Set: SHM #15 — Shadowmoor | Scryfall ID: bea1e2c4-1671-4322-b8ba-e4e1a879cf37 | Oracle ID: e4ecd56c-216d-4c3a-9dfa-09ae1be03e4f
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::NIVEOUS_WISPS,
    oracle_id = "e4ecd56c-216d-4c3a-9dfa-09ae1be03e4f",
    scryfall_id = "bea1e2c4-1671-4322-b8ba-e4e1a879cf37",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Niveous Wisps",
        mana_cost = mana!("{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::continuous(
                &Filter::This,
                Modifier::SetColor(ColorSet::from_slice(&[Color::White])),
                Duration::UntilEndOfTurn
            ),
            Effect::TapTarget,
            Effect::draw(1),
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
