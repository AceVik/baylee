//! Jace's Defeat — {1}{U} — Instant
//! Oracle: Counter target blue spell. If it was a Jace planeswalker spell, scry 2.
//! Set: HOU #38 — Hour of Devastation | Scryfall ID: c6b103c1-9b25-4bfe-9081-570977e9fdad | Oracle ID: 8ed8e27b-2137-4e19-99bb-5e0d6d32e3af
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BLUE_SPELL: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Blue]));

static A_JACE: Filter = Filter::And(&[
    Filter::HasType(TypeSet::PLANESWALKER),
    Filter::HasSubtype(subtypes::planeswalker::JACE),
]);

card!(
    index = index::JACE_S_DEFEAT,
    oracle_id = "8ed8e27b-2137-4e19-99bb-5e0d6d32e3af",
    scryfall_id = "c6b103c1-9b25-4bfe-9081-570977e9fdad",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Jace's Defeat",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::CounterTargetSpell,
            Effect::IfCondition {
                condition: Condition::ObjectMatches {
                    what: &TargetSpec::Object(&Filter::Any),
                    filter: &A_JACE
                },
                then: &[Effect::scry(2)],
                otherwise: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Spell(&BLUE_SPELL)))
    ),],
);
