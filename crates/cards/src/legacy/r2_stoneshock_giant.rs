//! Stoneshock Giant as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EFFECT1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasKeyword(KeywordSet::FLYING)),
    Filter::ControlledByOpponent,
]);

card!(
    index = index::STONESHOCK_GIANT,
    oracle_id = "dd2c0046-dc31-44f7-8601-7ec77515b926",
    scryfall_id = "ff560915-5687-452f-983a-887929b44b65",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Stoneshock Giant",
        mana_cost = mana!("{3}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::GIANT],
        power = Some(5),
        toughness = Some(4),
    ),],
    abilities = &[
        activated!(cost!("{6}{R}{R}"), &[Effect::Monstrosity(Amount::Fixed(3))]),
        triggered!(
            Trigger::BecomesMonstrous,
            &[Effect::continuous(
                &EFFECT1,
                Modifier::AddKeyword(KeywordSet::CANT_BLOCK),
                Duration::UntilEndOfTurn
            )]
        ),
    ],
);
