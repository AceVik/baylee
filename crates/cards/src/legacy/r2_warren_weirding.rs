//! Warren Weirding as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision
//! 3)`). A verbatim copy of the definition from before the fix, so a record
//! from before it replays with the hashes it holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static REM_COND1: Filter = Filter::HasSubtype(subtypes::creature::GOBLIN);

card!(
    index = index::WARREN_WEIRDING,
    oracle_id = "d9c1c4d5-cc60-4762-9fc1-c768a1f61539",
    scryfall_id = "524aa84d-7838-4664-b30c-3c242b46fc6b",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Warren Weirding",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::KINDRED.union(TypeSet::SORCERY),
        subtypes = &[subtypes::creature::GOBLIN],
    ),],
    abilities = &[spell!(
        &[Effect::CaptureAffected {
            first: &[Effect::SacrificeFilter {
                who: PlayerRel::Chosen,
                filter: &Filter::CREATURE
            }],
            then: &[Effect::ForEachRemembered {
                filter: &REM_COND1,
                effects: &[Effect::CaptureAffected {
                    first: &[Effect::CreateTokensFor {
                        player: PlayerRel::Chosen,
                        token: &generated_tokens::GOBLIN_ROGUE_1_1_BLACK,
                        amount: Amount::Fixed(2)
                    }],
                    then: &[Effect::ForEachRemembered {
                        filter: &Filter::CREATURE,
                        effects: &[Effect::ModifyEvent {
                            modifier: Modifier::AddKeyword(KeywordSet::HASTE),
                            duration: Duration::UntilEndOfTurn
                        }]
                    }]
                }]
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),],
);
