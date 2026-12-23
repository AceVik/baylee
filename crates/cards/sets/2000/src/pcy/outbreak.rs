//! Outbreak — {3}{B} — Sorcery
//! Oracle: You may discard a Swamp card rather than pay this spell's mana cost.
//! Oracle: Choose a creature type. All creatures of that type get -1/-1 until end of turn.
//! Set: PCY #71 — Prophecy | Scryfall ID: f43c30d9-23a5-4872-925d-3427f5f57995 | Oracle ID: 05079cee-b190-42d7-b59f-130cb545cab7
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "A Swamp card": any card with the land type, a nonbasic one too.
static SWAMP_CARD: Filter = Filter::HasSubtype(subtypes::land::SWAMP);
static OF_THAT_TYPE: Filter = Filter::And(&[Filter::CREATURE, Filter::MatchesChosenTypeOfSource]);

card!(
    index = index::OUTBREAK,
    oracle_id = "05079cee-b190-42d7-b59f-130cb545cab7",
    scryfall_id = "f43c30d9-23a5-4872-925d-3427f5f57995",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Outbreak",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::SORCERY,
        alternative_costs = &[AlternativeCost {
            cost: cost!(Discard(&SWAMP_CARD)),
            condition: AltCondition::Always,
        }],
    ),],
    abilities = &[spell!(&[
        Effect::ChooseCreatureType { exclude: None },
        Effect::PumpFilter {
            filter: &OF_THAT_TYPE,
            controlled_by: None,
            power: Amount::NegXFixed(1),
            toughness: Amount::NegXFixed(1),
            keywords: KeywordSet::EMPTY,
            duration: Duration::UntilEndOfTurn
        }
    ]),],
);
