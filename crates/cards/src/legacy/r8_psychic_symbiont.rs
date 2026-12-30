//! Psychic Symbiont before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::PSYCHIC_SYMBIONT,
    oracle_id = "34439fb2-0272-4624-aa4c-9ea439b60489",
    scryfall_id = "1145d817-9c84-4acd-977c-fe00325568fd",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Psychic Symbiont",
        mana_cost = mana!("{4}{U}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::NIGHTMARE, subtypes::creature::HORROR],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[
            Effect::draw(1),
            Effect::DiscardForPlayers {
                who: PlayerRel::Chosen,
                count: 1
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);
