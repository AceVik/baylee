//! Essence Bottle as rules revision 5 holds it: only in part. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::ESSENCE_BOTTLE,
    oracle_id = "76f839b0-1d4c-4ad9-b44f-a8a13d6d109f",
    scryfall_id = "7e3c7760-04d8-424d-a097-df0ca8297837",
    coverage = Coverage::Partial(
        "Only the {3}, {T} elixir-counter ability is supported; removing all counters as an activation cost and recording that number for life gain is unsupported."
    ),
    faces = &[face!(
        name = "Essence Bottle",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
    ),],
    // NOT SUPPORTED: {T}, remove all elixir counters as a cost, then gain twice that many life.
    abilities = &[activated!(
        cost!("{3}", TapSelf),
        &[Effect::AddCounterSource {
            kind: counters::ELIXIR,
            amount: Amount::Fixed(1)
        }],
    )],
);
