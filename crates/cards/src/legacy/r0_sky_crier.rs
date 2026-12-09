//! Sky Crier as rules revision 0 plays it.
//! "You and target opponent each draw" is two instructions, the controller
//! drawing first (fixed in revision 1: one instruction, the active player
//! first, CR 121.2c). A verbatim copy of the definition from before the fix,
//! so a record from before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SKY_CRIER,
    oracle_id = "d88c2375-65ec-4909-aef3-ee1a658a07cc",
    scryfall_id = "98e01fa9-9127-4250-94f1-39e71cc3c2bc",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::FLYING.union(KeywordSet::LIFELINK),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Sky Crier",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::BIRD, subtypes::creature::CITIZEN],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        cost!("{3}{W}"),
        &[
            Effect::draw(1),
            Effect::DrawCardsFor {
                amount: Amount::Fixed(1),
                who: PlayerRel::Chosen
            }
        ],
        target = Some(TargetSpec::AnyOpponent)
    ),],
);
