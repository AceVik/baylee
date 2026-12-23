//! Roar of Jukai — {2}{G} — Instant — Arcane
//! Oracle: If you control a Forest, each blocked creature gets +2/+2 until end of turn.
//! Oracle: Splice onto Arcane—An opponent gains 5 life. (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
//! Set: BOK #140 — Betrayers of Kamigawa | Scryfall ID: 66b70649-12f8-47b9-9959-40323684a777 | Oracle ID: d611c594-dd2d-4f4b-a958-1f05f22f7f36
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ONTO_ARCANE: Filter = Filter::HasSubtype(subtypes::spell::ARCANE);
static A_FOREST: Filter = Filter::HasSubtype(subtypes::land::FOREST);
static BLOCKED: Filter = Filter::And(&[Filter::CREATURE, Filter::Blocked]);

card!(
    index = index::ROAR_OF_JUKAI,
    oracle_id = "d611c594-dd2d-4f4b-a958-1f05f22f7f36",
    scryfall_id = "66b70649-12f8-47b9-9959-40323684a777",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::SPLICE,
    faces = &[face!(
        name = "Roar of Jukai",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::INSTANT,
        subtypes = &[subtypes::spell::ARCANE],
    ),],
    abilities = &[
        AbilityDef::splice(&ONTO_ARCANE, cost!(Do(CostDeed::OpponentGainsLife(5)))),
        spell!(&[Effect::IfCondition {
            condition: Condition::ControlCount(&A_FOREST, 1),
            then: &[Effect::PumpFilter {
                filter: &BLOCKED,
                controlled_by: None,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }],
            otherwise: &[]
        }]),
    ],
);
