//! Trial // Error — {W}{U} // {U}{B} — Instant // Instant
//! Oracle: Return all creatures blocking or blocked by target creature to their owner's hand.
//! Oracle: Counter target multicolored spell.
//! Set: C16 #239 — Commander 2016 | Scryfall ID: 383451e1-9b97-4c85-a044-7c68b61c8c65 | Oracle ID: a40bebe3-6f00-4754-9f70-351055e3b524
//! Face: Trial — {W}{U} — Instant
//! Face: Error — {U}{B} — Instant
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static IN_COMBAT_WITH_IT: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Or(&[Filter::BlockingReference, Filter::BlockedByReference]),
]);
static MULTICOLORED: Filter = Filter::And(&[
    Filter::Not(&Filter::IsColorless),
    Filter::Not(&Filter::Monocolored),
]);

card!(
    index = index::TRIAL,
    oracle_id = "a40bebe3-6f00-4754-9f70-351055e3b524",
    scryfall_id = "383451e1-9b97-4c85-a044-7c68b61c8c65",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue, Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Trial",
            mana_cost = mana!("{W}{U}"),
            types = TypeSet::INSTANT,
            abilities = &[spell!(
                &[Effect::ReturnAllToHand {
                    filter: &IN_COMBAT_WITH_IT,
                    opponents_only: false
                }],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
            ),],
        ),
        face!(
            name = "Error",
            mana_cost = mana!("{U}{B}"),
            types = TypeSet::INSTANT,
            abilities = &[spell!(
                &[Effect::CounterTargetSpell],
                targets = Some(TargetReq::one(TargetSpec::Spell(&MULTICOLORED)))
            ),],
        ),
    ],
);
