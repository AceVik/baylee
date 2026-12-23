//! Surge of Salvation — {W} — Instant
//! Oracle: You and permanents you control gain hexproof until end of turn. Prevent all damage that black and/or red sources would deal to creatures you control this turn.
//! Set: MOM #41 — March of the Machine | Scryfall ID: 41d25ee5-0348-4206-bb6a-ccb0a599ac87 | Oracle ID: b9a62c6b-5848-44b1-932b-8d5de2560976
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static BLACK_OR_RED: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Black, Color::Red]));

card!(
    index = index::SURGE_OF_SALVATION,
    oracle_id = "b9a62c6b-5848-44b1-932b-8d5de2560976",
    scryfall_id = "41d25ee5-0348-4206-bb6a-ccb0a599ac87",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Surge of Salvation",
        mana_cost = mana!("{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[
        Effect::continuous(
            &Filter::Any,
            Modifier::PlayerHexproof {
                who: PlayerRel::You
            },
            Duration::UntilEndOfTurn
        ),
        Effect::PumpFilter {
            filter: &Filter::ControlledByYou,
            controlled_by: None,
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(0),
            keywords: KeywordSet::HEXPROOF,
            duration: Duration::UntilEndOfTurn
        },
        Effect::continuous(
            &Filter::YOUR_CREATURE,
            Modifier::PreventDamageFrom(&BLACK_OR_RED),
            Duration::UntilEndOfTurn
        )
    ]),],
);
