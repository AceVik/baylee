//! Chatterfang, Squirrel General as rules revision 5 holds it: one Squirrel is
//! added to the tokens of an event, however many they are. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COST1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::SQUIRREL),
    Filter::ControlledByYou,
]);

card!(
    index = index::CHATTERFANG_SQUIRREL_GENERAL,
    oracle_id = "f15b3b76-d38a-48db-bb44-3296183c8641",
    scryfall_id = "1785cf85-1ac0-4246-9b89-1a8221a8e1b2",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FORESTWALK,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Chatterfang, Squirrel General",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::SQUIRREL, subtypes::creature::WARRIOR],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        AbilityDef::Replacement(ReplacementRule::AdditionalTokenCreation {
            controller_filter: &Filter::ControlledByYou,
            token_filter: &Filter::Any,
            bonus_token: &generated_tokens::SQUIRREL_1_1_GREEN,
            match_count: false,
            condition: None
        }),
        activated!(
            cost!("{B}", SacrificeX(&COST1)),
            &[Effect::PumpTarget {
                power: Amount::X,
                toughness: Amount::NegX,
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }],
            target = Some(TargetSpec::Object(&Filter::CREATURE))
        ),
    ],
);
