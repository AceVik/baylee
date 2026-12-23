//! Sphinx of Foresight — {2}{U}{U} — Creature — Sphinx
//! Oracle: You may reveal this card from your opening hand. If you do, scry 3 at the beginning of your first upkeep.
//! Oracle: Flying
//! Oracle: At the beginning of your upkeep, scry 1.
//! Set: RNA #55 — Ravnica Allegiance | Scryfall ID: cf2386fd-edc0-4731-8f4e-7a7c45548bf3 | Oracle ID: d1108bd1-87b2-4795-9690-54ff4504e04f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SPHINX_OF_FORESIGHT,
    oracle_id = "d1108bd1-87b2-4795-9690-54ff4504e04f",
    scryfall_id = "cf2386fd-edc0-4731-8f4e-7a7c45548bf3",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sphinx of Foresight",
        mana_cost = mana!("{2}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPHINX],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        AbilityDef::opening_hand_reveal_at_first_upkeep(&[Effect::scry(3)]),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::scry(1)]
        ),
    ],
);
