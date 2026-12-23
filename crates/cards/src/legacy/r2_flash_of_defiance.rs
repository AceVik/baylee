//! Flash of Defiance as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static EFFECT1: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::CREATURE,
        Filter::HasColor(ColorSet::from_slice(&[Color::Green])),
    ]),
    Filter::And(&[
        Filter::CREATURE,
        Filter::HasColor(ColorSet::from_slice(&[Color::White])),
    ]),
]);

card!(
    index = index::FLASH_OF_DEFIANCE,
    oracle_id = "9f66855d-3ae8-4163-a5f1-aa23a9cd06a5",
    scryfall_id = "3e550776-b806-4f66-8aab-e6a5dac6d5cc",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Flash of Defiance",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::SORCERY,
        flashback = Some(mana!("{1}{R}")),
        flashback_parts = &[CostPart::PayLife(3)],
    ),],
    abilities = &[spell!(&[Effect::continuous(
        &EFFECT1,
        Modifier::AddKeyword(KeywordSet::CANT_BLOCK),
        Duration::UntilEndOfTurn
    )]),],
);
