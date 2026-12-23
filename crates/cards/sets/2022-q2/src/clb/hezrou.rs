//! Hezrou // Demonic Stench — {5}{B}{B} — Creature — Frog Demon // Instant — Adventure
//! Oracle: Whenever one or more creatures you control become blocked, each blocking creature gets -1/-1 until end of turn.
//! Oracle: Each creature that blocked this turn gets -1/-1 until end of turn. (Then exile this card. You may cast the creature later from exile.)
//! Set: CLB #131 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: 0c2f40e7-82b0-4847-994d-9326a88c4965 | Oracle ID: 65d257c2-b3be-4244-a74c-bc4b5d7cedc3
//! Face: Hezrou — {5}{B}{B} — Creature — Frog Demon
//! Face: Demonic Stench — {B} — Instant — Adventure
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BLOCKING_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::Blocking]);
static BLOCKED_THIS_TURN: Filter = Filter::And(&[Filter::CREATURE, Filter::BlockedThisTurn]);

card!(
    index = index::HEZROU,
    oracle_id = "65d257c2-b3be-4244-a74c-bc4b5d7cedc3",
    scryfall_id = "0c2f40e7-82b0-4847-994d-9326a88c4965",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Hezrou",
            mana_cost = mana!("{5}{B}{B}"),
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::FROG, subtypes::creature::DEMON],
            power = Some(6),
            toughness = Some(6),
            abilities = &[triggered!(
                Trigger::AtOnce {
                    what: AtOnce::BecomeBlocked,
                    filter: &Filter::YOUR_CREATURE
                },
                &[Effect::PumpFilter {
                    filter: &BLOCKING_CREATURE,
                    controlled_by: None,
                    power: Amount::NegXFixed(1),
                    toughness: Amount::NegXFixed(1),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                }]
            )],
        ),
        face!(
            name = "Demonic Stench",
            mana_cost = mana!("{B}"),
            types = TypeSet::INSTANT,
            subtypes = &[subtypes::spell::ADVENTURE],
            abilities = &[spell!(&[Effect::PumpFilter {
                filter: &BLOCKED_THIS_TURN,
                controlled_by: None,
                power: Amount::NegXFixed(1),
                toughness: Amount::NegXFixed(1),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }])],
            adventure = true,
        ),
    ],
);
