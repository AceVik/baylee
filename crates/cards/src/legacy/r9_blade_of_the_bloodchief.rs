//! Blade of the Bloodchief as rules revision 9 holds it: a creature type names
//! creatures only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNT1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::AttachedToBySource,
    Filter::HasSubtype(subtypes::creature::VAMPIRE),
]);

card!(
    index = index::BLADE_OF_THE_BLOODCHIEF,
    oracle_id = "8985e545-07c3-45f9-9058-fe3c1f50de04",
    scryfall_id = "34e7bebf-1844-476c-a947-978393908fa2",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Blade of the Bloodchief",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        equip!(cost!("{1}")),
        triggered!(
            Trigger::Dies(&Filter::CREATURE),
            &[Effect::AddCounterFilter {
                filter: &Filter::AttachedToBySource,
                kind: CounterKind::P1P1,
                amount: Amount::Plus {
                    base: &Amount::CountOf {
                        filter: &COUNT1,
                        zone: ZoneSel::Battlefield
                    },
                    offset: 1
                }
            }]
        ),
    ],
);
