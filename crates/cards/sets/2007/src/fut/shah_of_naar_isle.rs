//! Shah of Naar Isle — {3}{R} — Creature — Efreet
//! Oracle: Trample
//! Oracle: Echo {0} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! Oracle: When this creature's echo cost is paid, each opponent may draw up to three cards.
//! Set: FUT #119 — Future Sight | Scryfall ID: cee5e9e3-e3ae-4e1b-a8fb-48c523631105 | Oracle ID: 31c978b4-06d7-4e9d-82da-bfa4ef16f470
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SHAH_OF_NAAR_ISLE,
    oracle_id = "31c978b4-06d7-4e9d-82da-bfa4ef16f470",
    scryfall_id = "cee5e9e3-e3ae-4e1b-a8fb-48c523631105",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Shah of Naar Isle",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::EFREET],
        power = Some(6),
        toughness = Some(6),
    ),],
    abilities = &[
        AbilityDef::Echo { cost: mana!("{0}") },
        triggered!(
            Trigger::Performs {
                action: KeywordAction::PayEcho,
                who: PlayerRel::You,
                filter: &Filter::This
            },
            &[Effect::ForEachPlayer {
                players: PlayerRel::EachOpponent,
                effects: &[Effect::ChooseNumberEx {
                    chooser: PlayerRel::EventPlayer,
                    min: Amount::Fixed(0),
                    max: Amount::Fixed(3),
                    prompt: NumberChoiceKind::Choice,
                    pay_cost: None,
                    then: &[Effect::DrawCardsFor {
                        amount: Amount::ResolutionChosenNumber,
                        who: PlayerRel::EventPlayer
                    }]
                }]
            }]
        ),
    ],
);
