//! Fleshwrither — {2}{B}{B} — Creature — Horror
//! Oracle: Transfigure {1}{B}{B} ({1}{B}{B}, Sacrifice this creature: Search your library for a creature card with the same mana value as this creature, put that card onto the battlefield, then shuffle. Transfigure only as a sorcery.)
//! Set: FUT #84 — Future Sight | Scryfall ID: 08e1a646-6925-4a53-a99c-8951af016a7a | Oracle ID: 49815e6d-b9c5-4e45-949e-34d34b3543e8
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SAME_COST_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::SameManaValueAsSource]);

card!(
    index = index::FLESHWRITHER,
    oracle_id = "49815e6d-b9c5-4e45-949e-34d34b3543e8",
    scryfall_id = "08e1a646-6925-4a53-a99c-8951af016a7a",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fleshwrither",
        mana_cost = mana!("{2}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HORROR],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        // Transfigure (CR 702.71a).
        activated!(
            cost!("{1}{B}{B}", SacrificeSelf),
            &[Effect::SearchLibrary {
                filter: &SAME_COST_CREATURE,
                finds: &[Find::BATTLEFIELD],
                optional: true
            }],
            timing = ActivationTiming::SorcerySpeed
        ),
    ],
);
