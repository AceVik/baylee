//! Chimeric Coils as rules revision 5 holds it: "sacrifice it" was done by
//! whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CHIMERIC_COILS,
    oracle_id = "dd42b9eb-c341-4712-88ee-fce38aace663",
    scryfall_id = "9cbe14e2-89f2-4458-a84f-08ed3c6ae3d7",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Chimeric Coils",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[activated!(
        cost!("{X}{1}"),
        &[
            Effect::continuous(
                &Filter::This,
                Modifier::AddType(TypeSet::CREATURE),
                Duration::Indefinitely
            ),
            Effect::continuous(
                &Filter::This,
                Modifier::AddType(TypeSet::ARTIFACT),
                Duration::Indefinitely
            ),
            Effect::continuous(
                &Filter::This,
                Modifier::ReplaceCreatureTypes(subtypes::creature::CONSTRUCT),
                Duration::Indefinitely
            ),
            Effect::SetPTFilter {
                filter: &Filter::This,
                power: Amount::X,
                toughness: Amount::X,
                duration: Duration::Indefinitely
            },
            Effect::AtNextEndStep {
                effects: &[Effect::SacrificeEvent]
            }
        ]
    ),],
);
