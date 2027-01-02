//! Boldwyr Intimidator as rules revision 9 holds it: a creature type names
//! creatures only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BLOCKER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::COWARD),
]);

card!(
    index = index::BOLDWYR_INTIMIDATOR,
    oracle_id = "6ad1d8d0-06c0-4804-af5f-60ffb358f371",
    scryfall_id = "aba9a42c-6bb8-4f77-9d3a-e749713b2431",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Boldwyr Intimidator",
        mana_cost = mana!("{5}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::GIANT, subtypes::creature::WARRIOR],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::WARRIOR)
            ]),
            Modifier::CantBeBlockedBy(&BLOCKER1)
        ),
        activated!(
            cost!("{R}"),
            &[Effect::continuous(
                &Filter::This,
                Modifier::ReplaceCreatureTypes(subtypes::creature::COWARD),
                Duration::UntilEndOfTurn
            )],
            target = Some(TargetSpec::Object(&Filter::CREATURE))
        ),
        activated!(
            cost!("{2}{R}"),
            &[Effect::continuous(
                &Filter::This,
                Modifier::ReplaceCreatureTypes(subtypes::creature::WARRIOR),
                Duration::UntilEndOfTurn
            )],
            target = Some(TargetSpec::Object(&Filter::CREATURE))
        ),
    ],
);
