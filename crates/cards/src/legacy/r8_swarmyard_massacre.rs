//! Swarmyard Massacre before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNT1: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::HasSubtype(subtypes::creature::INSECT),
        Filter::ControlledByYou,
    ]),
    Filter::And(&[
        Filter::HasSubtype(subtypes::creature::RAT),
        Filter::ControlledByYou,
    ]),
    Filter::And(&[
        Filter::HasSubtype(subtypes::creature::SPIDER),
        Filter::ControlledByYou,
    ]),
    Filter::And(&[
        Filter::HasSubtype(subtypes::creature::SQUIRREL),
        Filter::ControlledByYou,
    ]),
]);

static PUMP_ALL2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasSubtype(subtypes::creature::INSECT)),
    Filter::Not(&Filter::HasSubtype(subtypes::creature::RAT)),
    Filter::Not(&Filter::HasSubtype(subtypes::creature::SPIDER)),
    Filter::Not(&Filter::HasSubtype(subtypes::creature::SQUIRREL)),
]);

card!(
    index = index::SWARMYARD_MASSACRE,
    oracle_id = "50e7ae38-2a66-4e32-bfb3-fefbae0caa61",
    scryfall_id = "8486f472-afad-4fdd-a57a-d20d8871b543",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Swarmyard Massacre",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::CreateTokenN {
            token: &generated_tokens::SQUIRREL_1_1_GREEN,
            amount: Amount::Fixed(2)
        },
        Effect::PumpFilter {
            filter: &PUMP_ALL2,
            controlled_by: None,
            power: Amount::Negated(&Amount::CountOf {
                filter: &COUNT1,
                zone: ZoneSel::Battlefield
            }),
            toughness: Amount::Negated(&Amount::CountOf {
                filter: &COUNT1,
                zone: ZoneSel::Battlefield
            }),
            keywords: KeywordSet::EMPTY,
            duration: Duration::UntilEndOfTurn
        }
    ]),],
);
