//! Cutthroat Negotiator — {2}{U}{R} — Creature — Orc Pirate
//! Oracle: Parley — Whenever this creature attacks, each player reveals the top card of their library. For each nonland card revealed this way, you create a tapped Treasure token. Then each player draws a card.
//! Set: MOC #40 — March of the Machine Commander | Scryfall ID: da250f2e-10f9-4626-af52-28ed70db94e5 | Oracle ID: af14101a-9cc0-4bd3-a9f9-2726353e40ff
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CUTTHROAT_NEGOTIATOR,
    oracle_id = "af14101a-9cc0-4bd3-a9f9-2726353e40ff",
    scryfall_id = "da250f2e-10f9-4626-af52-28ed70db94e5",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Cutthroat Negotiator",
        mana_cost = mana!("{2}{U}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ORC, subtypes::creature::PIRATE],
        power = Some(4),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[
            Effect::RepeatEach {
                domain: RepeatDomain::EachPlayer,
                effects: &[Effect::RevealTop {
                    player: PlayerRel::EventPlayer,
                    count: Amount::Fixed(1),
                    filter: &Filter::Any,
                    if_matches: &[],
                    otherwise: &[]
                }]
            },
            Effect::CreateTokenModified {
                token: &generated_tokens::TREASURE,
                amount: Amount::ThisWayBy {
                    what: ThisWay::Revealed(&Filter::NONLAND),
                    who: PlayerRel::EachPlayer
                },
                tapped: true,
                haste: false
            },
            Effect::DrawCardsFor {
                amount: Amount::Fixed(1),
                who: PlayerRel::EachPlayer
            }
        ]
    ),],
);
