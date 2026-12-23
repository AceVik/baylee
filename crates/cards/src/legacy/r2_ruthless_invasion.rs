//! Ruthless Invasion as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static EFFECT1: Filter = Filter::And(&[Filter::CREATURE, Filter::LacksType(TypeSet::ARTIFACT)]);

card!(
    index = index::RUTHLESS_INVASION,
    oracle_id = "88bbbc00-0704-4dc0-897f-93184b2e1eed",
    scryfall_id = "bc2bbff9-af57-4858-9351-d148b8c4bc3a",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Ruthless Invasion",
        mana_cost = mana!("{3}{R/P}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::continuous(
        &EFFECT1,
        Modifier::AddKeyword(KeywordSet::CANT_BLOCK),
        Duration::UntilEndOfTurn
    )]),],
);
