//! Transmogrifying Licid as rules revision 5 holds it: played in part, with a
//! printed sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

// NOT SUPPORTED: Licid creature-to-Aura reconfiguration and ending the effect are not supported; plays as a 2/2 artifact creature whose Aura static abilities give an attached creature +1/+1 and make it an artifact in addition to its other types
card!(
    index = index::TRANSMOGRIFYING_LICID,
    oracle_id = "4f484927-0e8e-493d-93bc-ed190965dad9",
    scryfall_id = "1a115563-81da-42f6-95c4-22ae7bb51a0f",
    coverage = Coverage::Partial(
        "Licid creature-to-Aura reconfiguration and ending the effect are not supported; plays as a 2/2 artifact creature whose Aura static abilities give an attached creature +1/+1 and make it an artifact in addition to its other types",
    ),
    faces = &[face!(
        name = "Transmogrifying Licid",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::LICID],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        static_ability!(Filter::AttachedToBySource, Modifier::ModifyPT(1, 1)),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::AddType(TypeSet::ARTIFACT),
        ),
    ],
);
