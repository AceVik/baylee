//! Devour Intellect as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::DEVOUR_INTELLECT,
    oracle_id = "abf8264e-d020-4939-8092-83469b1a2244",
    scryfall_id = "13c34f2d-2eac-4241-8b23-9cab3268c254",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Devour Intellect",
        mana_cost = mana!("{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::PumpTarget {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            },
            Effect::IfCondition {
                condition: Condition::TreasureManaWasSpent,
                then: &[Effect::RevealHandDiscard {
                    filter: &Filter::NONLAND
                }],
                otherwise: &[Effect::DiscardForPlayers {
                    who: PlayerRel::Chosen,
                    count: 1
                }]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);
