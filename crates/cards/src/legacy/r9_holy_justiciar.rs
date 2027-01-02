//! Holy Justiciar as rules revision 9 holds it: a creature type names creatures
//! only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COND1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::ZOMBIE),
]);

card!(
    index = index::HOLY_JUSTICIAR,
    oracle_id = "9edcf49b-2767-48bd-8fbe-968527cbddf4",
    scryfall_id = "640cad49-1db3-4611-a80d-7ce95f000fad",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Holy Justiciar",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CLERIC],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        cost!("{2}{W}", TapSelf),
        &[
            Effect::TapTarget,
            Effect::IfCondition {
                condition: Condition::ObjectMatches {
                    what: &TargetSpec::Object(&Filter::Any),
                    filter: &COND1
                },
                then: &[Effect::exile(TargetSpec::Object(&Filter::CREATURE))],
                otherwise: &[]
            }
        ],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),],
);
