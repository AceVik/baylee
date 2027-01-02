//! Silver Bolt as rules revision 9 holds it: a creature type names creatures
//! only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static REM_COND1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::WEREWOLF),
]);

card!(
    index = index::SILVER_BOLT,
    oracle_id = "b29a0686-2246-47a9-974d-4425e8a5546c",
    scryfall_id = "eb2c05a8-db56-4397-9b6c-5accb2d3f81f",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Silver Bolt",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[activated!(
        cost!("{3}", TapSelf, SacrificeSelf),
        &[Effect::CaptureAffected {
            first: &[Effect::DealDamage {
                amount: Amount::Fixed(3),
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            then: &[Effect::ForEachRemembered {
                filter: &REM_COND1,
                effects: &[Effect::destroy_all(&Filter::IsRemembered)]
            }]
        }],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),],
);
