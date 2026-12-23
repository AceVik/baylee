//! General Tazri as rules revision 5 holds it: it searches without asking
//! whether to, and a search declined still counts as one. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

static ALLIES_YOU_CONTROL: Filter = Filter::And(&[
    Filter::HasSubtype(creature::ALLY),
    Filter::CREATURE,
    Filter::ControlledByYou,
]);
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes::{self, creature};

static ALLY_CARD: Filter = Filter::And(&[Filter::HasSubtype(creature::ALLY), Filter::CREATURE]);

card!(
    index = index::GENERAL_TAZRI,
    oracle_id = "b0f19cba-1339-4518-8320-d7b1dcaf2eb0",
    scryfall_id = "34e9aa86-1a31-4c0f-928d-923f066286b6",
    faces = &[face!(
        name = "General Tazri",
        mana_cost = mana!("{4}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ALLY],
        power = Some(3),
        toughness = Some(4),
    )],
    color_identity = ColorSet::from_slice(&[
        Color::Black,
        Color::Green,
        Color::Red,
        Color::White,
        Color::Blue,
    ]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::SearchLibrary {
                filter: &ALLY_CARD,
                finds: &[Find::HAND],
                optional: true,
            }]
        ),
        activated!(
            cost!("{W}{U}{B}{R}{G}"),
            &[Effect::PumpFilter {
                filter: &ALLIES_YOU_CONTROL,
                controlled_by: None,
                power: Amount::DistinctColorsAmong(&ALLIES_YOU_CONTROL),
                toughness: Amount::DistinctColorsAmong(&ALLIES_YOU_CONTROL),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn,
            }]
        ),
    ],
);

// Engine-level coverage lives in baylee-engine m2 tests: with Maskwood
// Nexus on the battlefield, a non-Ally creature card in the library is
// a legal tutor option (cross-zone projection).
