//! Primitive Justice — {1}{R} — Sorcery
//! Oracle: As an additional cost to cast this spell, you may pay {1}{R} and/or {1}{G} any number of times.
//! Oracle: Destroy target artifact. For each additional {1}{R} you paid, destroy another target artifact. For each additional {1}{G} you paid, destroy another target artifact, and you gain 1 life.
//! Set: ME4 #130 — Masters Edition IV | Scryfall ID: 5bfe2504-5085-4dbd-b093-f0a1536b4526 | Oracle ID: cf38ac6e-e370-4ca5-90cd-26a1b812c63a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// One target artifact and another for each cost paid.
static ONE_AND_EACH: Amount = Amount::Plus {
    base: &Amount::Sum {
        left: &Amount::TimesCostPaid(0),
        right: &Amount::TimesCostPaid(1),
    },
    offset: 1,
};

card!(
    index = index::PRIMITIVE_JUSTICE,
    oracle_id = "cf38ac6e-e370-4ca5-90cd-26a1b812c63a",
    scryfall_id = "5bfe2504-5085-4dbd-b093-f0a1536b4526",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Primitive Justice",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::SORCERY,
        chosen_costs = &[
            ChosenCost::Repeated {
                cost: cost!("{1}{R}"),
                copies: false
            },
            ChosenCost::Repeated {
                cost: cost!("{1}{G}"),
                copies: false
            },
        ],
    ),],
    abilities = &[spell!(
        &[
            Effect::destroy(TargetSpec::Object(&Filter::ARTIFACT)),
            Effect::GainLife {
                amount: Amount::TimesCostPaid(1)
            },
        ],
        targets = Some(TargetReq::exactly_amount(
            TargetSpec::Object(&Filter::ARTIFACT),
            &ONE_AND_EACH
        ))
    ),],
);
