//! Demoralize as rules revision 2 holds it: the definition the reader wrote
//! before reader rules this file had not been regenerated through, until the
//! full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision 3)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::DEMORALIZE,
    oracle_id = "d0741810-0772-47f3-a709-4739fbf85576",
    scryfall_id = "2e2f16f9-4980-45e9-99bf-0e00e3008b1d",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Demoralize",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[
        Effect::PumpFilter {
            filter: &Filter::CREATURE,
            controlled_by: None,
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(0),
            keywords: KeywordSet::MENACE,
            duration: Duration::UntilEndOfTurn
        },
        Effect::IfCondition {
            condition: Condition::GraveyardCountAtLeast(7),
            then: &[Effect::continuous(
                &Filter::CREATURE,
                Modifier::AddKeyword(KeywordSet::CANT_BLOCK),
                Duration::UntilEndOfTurn
            )],
            otherwise: &[]
        }
    ]),],
);
