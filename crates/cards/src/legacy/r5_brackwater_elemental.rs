//! Brackwater Elemental as rules revision 5 holds it: "sacrifice it" was done
//! by whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::BRACKWATER_ELEMENTAL,
    oracle_id = "a8af4d61-1aed-415d-8d8e-7384194ee3e2",
    scryfall_id = "a96f2106-3524-4fc0-85df-8cf9d0901ea8",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Brackwater Elemental",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        unearth!("{2}{U}"),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[
                Effect::PumpFilter {
                    filter: &Filter::This,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                },
                Effect::AtNextEndStep {
                    effects: &[Effect::SacrificeEvent]
                }
            ]
        ),
        triggered!(
            Trigger::Blocks(&Filter::This),
            &[
                Effect::PumpFilter {
                    filter: &Filter::This,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                },
                Effect::AtNextEndStep {
                    effects: &[Effect::SacrificeEvent]
                }
            ]
        ),
    ],
);
