//! Attack-in-the-Box as rules revision 5 holds it: "sacrifice it" was done by
//! whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ATTACK_IN_THE_BOX,
    oracle_id = "f0fd78bb-cb83-4dfa-a910-0334d225f87c",
    scryfall_id = "a477dc3e-0fa1-4ce4-b3de-8cae0d1a0763",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Attack-in-the-Box",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::TOY],
        power = Some(2),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::MayDo {
            effects: &[
                Effect::PumpFilter {
                    filter: &Filter::This,
                    controlled_by: None,
                    power: Amount::Fixed(4),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                },
                Effect::AtNextEndStep {
                    effects: &[Effect::SacrificeEvent]
                }
            ]
        }]
    ),],
);
