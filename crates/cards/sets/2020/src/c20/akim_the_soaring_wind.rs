//! Akim, the Soaring Wind — {2}{U}{R}{W} — Legendary Creature — Bird Dinosaur
//! Oracle: Flying
//! Oracle: Whenever you create one or more tokens for the first time each turn, create a 1/1 white Bird creature token with flying.
//! Oracle: {3}{U}{R}{W}: Creature tokens you control gain double strike until end of turn.
//! Set: C20 #6 — Commander 2020 | Scryfall ID: 23736c5f-bd1c-4505-8639-5fb92cd74b21 | Oracle ID: 2a20530b-d1d6-4dac-8d08-f583bea55e6e
// IMPLEMENTED — written by hand from the Oracle text.

use crate::tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_CREATURE_TOKENS: Filter =
    Filter::And(&[Filter::CREATURE, Filter::IsToken, Filter::ControlledByYou]);

card!(
    index = index::AKIM_THE_SOARING_WIND,
    oracle_id = "2a20530b-d1d6-4dac-8d08-f583bea55e6e",
    scryfall_id = "23736c5f-bd1c-4505-8639-5fb92cd74b21",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Akim, the Soaring Wind",
        mana_cost = mana!("{2}{U}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::BIRD, subtypes::creature::DINOSAUR],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::FirstEachTurn(&Trigger::AtOnce {
                what: AtOnce::TokensCreated(PlayerRel::You),
                filter: &Filter::Any
            }),
            &[Effect::CreateToken {
                token: &tokens::BIRD_1_1_WHITE_FLYING
            }]
        ),
        activated!(
            cost!("{3}{U}{R}{W}"),
            &[Effect::PumpFilter {
                filter: &YOUR_CREATURE_TOKENS,
                controlled_by: None,
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::DOUBLE_STRIKE,
                duration: Duration::UntilEndOfTurn
            }]
        ),
    ],
);
