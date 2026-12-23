//! Darksteel Reactor — {4} — Artifact
//! Oracle: Indestructible (Effects that say "destroy" don't destroy this artifact.)
//! Oracle: At the beginning of your upkeep, you may put a charge counter on this artifact.
//! Oracle: When this artifact has twenty or more charge counters on it, you win the game.
//! Set: EOC #134 — Edge of Eternities Commander | Scryfall ID: a07dd78e-8348-41ad-b6dd-f8a709e051fe | Oracle ID: bc483bab-14fb-498d-9310-9c070766c7ae
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::DARKSTEEL_REACTOR,
    oracle_id = "bc483bab-14fb-498d-9310-9c070766c7ae",
    scryfall_id = "a07dd78e-8348-41ad-b6dd-f8a709e051fe",
    keywords = KeywordSet::INDESTRUCTIBLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Darksteel Reactor",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::MayDo {
                effects: &[Effect::AddCounter {
                    kind: CounterKind::Charge,
                    amount: Amount::Fixed(1)
                }]
            }]
        ),
        triggered!(
            Trigger::State(&Condition::CountersOnSelf(CounterKind::Charge, 20)),
            &[Effect::WinGame]
        ),
    ],
);
