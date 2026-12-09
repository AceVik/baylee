//! Haunting Apparition as rules revision 0 plays it: the Partial 1/2 flyer
//! whose power ignores the chosen player's graveyard (completed in revision
//! 1). A verbatim copy of the definition from before the fix, so a record
//! from before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::HAUNTING_APPARITION,
    oracle_id = "ced9130c-2865-49df-abdd-84069aa1b180",
    scryfall_id = "8ce9c58f-6470-4e0f-8f6b-457fbaac7451",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    coverage = Coverage::Partial(
        "has flying, chooses an opponent as it enters, and has base power and toughness 1/2; setting its power equal to 1 plus the number of green creature cards in the chosen player's graveyard is not in PtCount",
    ),
    faces = &[face!(
        name = "Haunting Apparition",
        mana_cost = mana!("{1}{U}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPIRIT],
        power = Some(1),
        toughness = Some(2),
        keywords = KeywordSet::FLYING,
        enter_modifiers = &[EnterModifier::ChooseOpponent],
    ),],
);
