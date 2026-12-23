//! Stonebinder's Familiar — {W} — Creature — Spirit Dog
//! Oracle: Whenever one or more cards are put into exile during your turn, put a +1/+1 counter on this creature. This ability triggers only once each turn.
//! Set: STX #31 — Strixhaven: School of Mages | Scryfall ID: 21de4a01-98d3-4af3-9c6e-29e16d2c1767 | Oracle ID: 87266dec-ac03-4f21-b235-67c14c3024db
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CARDS: Filter = Filter::Not(&Filter::IsToken);

card!(
    index = index::STONEBINDER_S_FAMILIAR,
    oracle_id = "87266dec-ac03-4f21-b235-67c14c3024db",
    scryfall_id = "21de4a01-98d3-4af3-9c6e-29e16d2c1767",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Stonebinder's Familiar",
        mana_cost = mana!("{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPIRIT, subtypes::creature::DOG],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::ChangesZoneAll {
            origin: None,
            destination: Some(ZoneRef::Exile),
            filter: &CARDS,
            exclude_self: false
        },
        &[Effect::AddCounterSource {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1)
        }],
        once_per_turn = true,
        condition = Some(Condition::TriggerOnly(&Condition::YourTurn))
    )],
);
