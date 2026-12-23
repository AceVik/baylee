//! Awe for the Guilds as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static EFFECT1: Filter = Filter::And(&[Filter::CREATURE, Filter::Monocolored]);

card!(
    index = index::AWE_FOR_THE_GUILDS,
    oracle_id = "cb50ec2e-cb27-4ee5-a7de-64ab93619cea",
    scryfall_id = "ec644ac3-07a2-43de-8173-9cc18e2ea2d9",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Awe for the Guilds",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::continuous(
        &EFFECT1,
        Modifier::AddKeyword(KeywordSet::CANT_BLOCK),
        Duration::UntilEndOfTurn
    )]),],
);
