//! Angel of Jubilation — {1}{W}{W}{W} — Creature — Angel
//! Oracle: Flying
//! Oracle: Other nonblack creatures you control get +1/+1.
//! Oracle: Players can't pay life or sacrifice creatures to cast spells or activate abilities.
//! Set: AVR #2 — Avacyn Restored | Scryfall ID: 16c5dfed-4dee-4e48-a445-89f03d7794e6 | Oracle ID: 36c2fc4c-7d8b-47c2-91c3-e356df60b219
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static OTHER_NONBLACK: Filter = Filter::And(&[
    Filter::ANOTHER_CREATURE_YOU_CONTROL,
    Filter::Not(&Filter::HasColor(ColorSet::BLACK)),
]);

card!(
    index = index::ANGEL_OF_JUBILATION,
    oracle_id = "36c2fc4c-7d8b-47c2-91c3-e356df60b219",
    scryfall_id = "16c5dfed-4dee-4e48-a445-89f03d7794e6",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING,
    faces = &[face!(
        name = "Angel of Jubilation",
        mana_cost = mana!("{1}{W}{W}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ANGEL],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(OTHER_NONBLACK, Modifier::ModifyPT(1, 1)),
        static_ability!(
            Filter::Any,
            Modifier::Rule(StaticRule::CantPayWith(CostBan {
                life: true,
                life_for_mana: true,
                sacrifice: Some(&Filter::CREATURE),
            }))
        ),
    ],
);
