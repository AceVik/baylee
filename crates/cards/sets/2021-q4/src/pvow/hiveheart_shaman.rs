//! Hiveheart Shaman — {3}{G} — Creature — Human Shaman
//! Oracle: Whenever this creature attacks, you may search your library for a basic land card that doesn't share a land type with a land you control, put that card onto the battlefield, then shuffle.
//! Oracle: {5}{G}: Create a 1/1 green Insect creature token. Put X +1/+1 counters on it, where X is the number of basic land types among lands you control. Activate only as a sorcery.
//! Set: VOW #202 — Innistrad: Crimson Vow | Scryfall ID: 33efdb5a-7667-4475-9905-95f8fc9be2d3 | Oracle ID: c3780529-d47e-48dc-86f6-c1a282c3b656
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static NO_SHARED_PLAINS: Filter = Filter::Or(&[
    Filter::Not(&Filter::HasSubtype(subtypes::land::PLAINS)),
    Filter::Not(&Filter::ControllerControls(&Filter::And(&[
        Filter::LAND,
        Filter::HasSubtype(subtypes::land::PLAINS),
    ]))),
]);
static NO_SHARED_ISLAND: Filter = Filter::Or(&[
    Filter::Not(&Filter::HasSubtype(subtypes::land::ISLAND)),
    Filter::Not(&Filter::ControllerControls(&Filter::And(&[
        Filter::LAND,
        Filter::HasSubtype(subtypes::land::ISLAND),
    ]))),
]);
static NO_SHARED_SWAMP: Filter = Filter::Or(&[
    Filter::Not(&Filter::HasSubtype(subtypes::land::SWAMP)),
    Filter::Not(&Filter::ControllerControls(&Filter::And(&[
        Filter::LAND,
        Filter::HasSubtype(subtypes::land::SWAMP),
    ]))),
]);
static NO_SHARED_MOUNTAIN: Filter = Filter::Or(&[
    Filter::Not(&Filter::HasSubtype(subtypes::land::MOUNTAIN)),
    Filter::Not(&Filter::ControllerControls(&Filter::And(&[
        Filter::LAND,
        Filter::HasSubtype(subtypes::land::MOUNTAIN),
    ]))),
]);
static NO_SHARED_FOREST: Filter = Filter::Or(&[
    Filter::Not(&Filter::HasSubtype(subtypes::land::FOREST)),
    Filter::Not(&Filter::ControllerControls(&Filter::And(&[
        Filter::LAND,
        Filter::HasSubtype(subtypes::land::FOREST),
    ]))),
]);
static NEW_BASIC: Filter = Filter::And(&[
    Filter::BASIC_LAND,
    NO_SHARED_PLAINS,
    NO_SHARED_ISLAND,
    NO_SHARED_SWAMP,
    NO_SHARED_MOUNTAIN,
    NO_SHARED_FOREST,
]);

card!(
    index = index::HIVEHEART_SHAMAN,
    oracle_id = "c3780529-d47e-48dc-86f6-c1a282c3b656",
    scryfall_id = "33efdb5a-7667-4475-9905-95f8fc9be2d3",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Hiveheart Shaman",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SHAMAN],
        power = Some(3),
        toughness = Some(5),
    ),],
    abilities = &[
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::SearchLibrary {
                filter: &NEW_BASIC,
                finds: &[Find::BATTLEFIELD],
                optional: true
            }]
        ),
        activated!(
            cost!("{5}{G}"),
            &[Effect::CreateTokenThenCounters {
                token: &generated_tokens::INSECT_1_1_GREEN,
                kind: CounterKind::P1P1,
                amount: Amount::BasicLandTypesAmong(&Filter::YOUR_LAND)
            }],
            timing = ActivationTiming::SorcerySpeed
        ),
    ],
);
