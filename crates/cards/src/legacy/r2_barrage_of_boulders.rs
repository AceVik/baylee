//! Barrage of Boulders as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static EACH1: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::ControlledByYou)]);

static CHECK2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::PowerAtLeast(4),
    Filter::ControlledByYou,
]);

card!(
    index = index::BARRAGE_OF_BOULDERS,
    oracle_id = "71a756f3-cd1e-4047-90ac-eda096b90647",
    scryfall_id = "2eb1a9f7-32ba-48fd-a7f7-788b0ec052c6",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Barrage of Boulders",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::DealDamageEach {
            amount: Amount::Fixed(1),
            filter: &EACH1
        },
        Effect::IfCondition {
            condition: Condition::ControlCount(&CHECK2, 1),
            then: &[Effect::continuous(
                &Filter::CREATURE,
                Modifier::AddKeyword(KeywordSet::CANT_BLOCK),
                Duration::UntilEndOfTurn
            )],
            otherwise: &[]
        }
    ]),],
);
