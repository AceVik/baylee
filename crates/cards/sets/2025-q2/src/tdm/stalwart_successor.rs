//! Stalwart Successor — {1}{B}{G} — Creature — Human Warrior
//! Oracle: Menace (This creature can't be blocked except by two or more creatures.)
//! Oracle: Whenever one or more counters are put on a creature you control, if it's the first time counters have been put on that creature this turn, put a +1/+1 counter on that creature.
//! Set: TDM #227 — Tarkir: Dragonstorm | Scryfall ID: 4a7b206f-8190-46e6-bb9e-44763d3eb4ac | Oracle ID: 45392882-e4b9-4c74-a10f-985c2b4e2be9
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::STALWART_SUCCESSOR,
    oracle_id = "45392882-e4b9-4c74-a10f-985c2b4e2be9",
    scryfall_id = "4a7b206f-8190-46e6-bb9e-44763d3eb4ac",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    keywords = KeywordSet::MENACE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Stalwart Successor",
        mana_cost = mana!("{1}{B}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARRIOR],
        power = Some(3),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::FirstCountersPut(&Filter::YOUR_CREATURE),
        &[Effect::AddCounterFilter {
            filter: &Filter::Reference,
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1)
        }]
    )],
);
