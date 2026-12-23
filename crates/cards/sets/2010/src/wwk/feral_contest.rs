//! Feral Contest — {3}{G} — Sorcery
//! Oracle: Put a +1/+1 counter on target creature you control. Another target creature blocks it this turn if able.
//! Set: WWK #100 — Worldwake | Scryfall ID: 215115fa-50a6-42c0-b3c6-8d18e7f65174 | Oracle ID: efbb5b87-d175-477e-a490-85dd98b62de6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FERAL_CONTEST,
    oracle_id = "efbb5b87-d175-477e-a490-85dd98b62de6",
    scryfall_id = "215115fa-50a6-42c0-b3c6-8d18e7f65174",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Feral Contest",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[
        // The blocking creature is the first group because `MustBlockIfAble` reads
        // its blocker there; both are chosen as the spell is cast.
        spell!(
            &[
                Effect::WithSecondTarget(&[Effect::AddCounter {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                }]),
                Effect::MustBlockIfAble {
                    blocker: TargetSpec::Object(&Filter::CREATURE),
                    attacker: TargetSpec::Object(&Filter::YOUR_CREATURE),
                    this_combat_only: false
                }
            ],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
            second_targets = Some(
                TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE))
                    .with_constraint(TargetConstraint::DistinctFromPriorTargetGroups)
            )
        ),
    ],
);
