//! Hydroid Krasis — {X}{G}{U} — Creature — Jellyfish Hydra Beast
//! Oracle: When you cast this spell, you gain half X life and draw half X cards. Round down each time.
//! Oracle: Flying, trample
//! Oracle: This creature enters with X +1/+1 counters on it.
//! Set: SOC #315 — Secrets of Strixhaven Commander | Scryfall ID: 52e5d3fe-46bc-4014-9819-5aa7c7e64838 | Oracle ID: 6bd872b2-5c40-4e11-9a7f-0136a51b0642
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static HALF_X: Amount = Amount::Half {
    base: &Amount::X,
    round_up: false,
};

card!(
    index = index::HYDROID_KRASIS,
    oracle_id = "6bd872b2-5c40-4e11-9a7f-0136a51b0642",
    scryfall_id = "52e5d3fe-46bc-4014-9819-5aa7c7e64838",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Green]),
    keywords = KeywordSet::FLYING.union(KeywordSet::TRAMPLE),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Hydroid Krasis",
        mana_cost = mana!("{X}{G}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::JELLYFISH,
            subtypes::creature::HYDRA,
            subtypes::creature::BEAST
        ],
        power = Some(0),
        toughness = Some(0),
        enter_modifiers = &[EnterModifier::WithCounters {
            kind: CounterKind::P1P1,
            amount: Amount::X
        }],
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&Filter::This),
        &[
            Effect::GainLife { amount: HALF_X },
            Effect::DrawCards { amount: HALF_X }
        ]
    ),],
);
