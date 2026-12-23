//! Molten Hydra as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MOLTEN_HYDRA,
    oracle_id = "cd5bc95d-4915-4c5a-9b57-2730adf69797",
    scryfall_id = "95234b29-9ac8-4200-b42d-9653ba51b010",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Partial(
        "Removing all +1/+1 counters as an activation cost is unsupported; the damage ability is omitted.",
    ),
    faces = &[face!(
        name = "Molten Hydra",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HYDRA],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[
        activated!(
            cost!("{1}{R}{R}"),
            &[Effect::AddCounterSource {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1),
            }],
        ),
        // NOT SUPPORTED: Remove all +1/+1 counters as a cost, then deal that much damage.
    ],
);
