//! Dragonsoul Knight before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DRAGONSOUL_KNIGHT,
    oracle_id = "f8fb5a40-4e32-4817-bf56-484add976475",
    scryfall_id = "3ef2daf4-45ff-4604-b572-31dfaf1e70fe",
    color_identity = ColorSet::from_slice(&[
        Color::Black,
        Color::Green,
        Color::Red,
        Color::Blue,
        Color::White
    ]),
    keywords = KeywordSet::FIRST_STRIKE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dragonsoul Knight",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::KNIGHT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[activated!(
        cost!("{W}{U}{B}{R}{G}"),
        &[
            Effect::continuous(
                &Filter::This,
                Modifier::AddSubtype(subtypes::creature::DRAGON),
                Duration::UntilEndOfTurn
            ),
            Effect::continuous(
                &Filter::This,
                Modifier::AddKeyword(KeywordSet::FLYING.union(KeywordSet::TRAMPLE)),
                Duration::UntilEndOfTurn
            ),
            Effect::PumpFilter {
                filter: &Filter::This,
                controlled_by: None,
                power: Amount::Fixed(5),
                toughness: Amount::Fixed(3),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }
        ]
    ),],
);
