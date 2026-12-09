//! Flumph as rules revision 0 plays it.
//! "You and target opponent each draw" is two instructions, the controller
//! drawing first (fixed in revision 1: one instruction, the active player
//! first, CR 121.2c). A verbatim copy of the definition from before the fix,
//! so a record from before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FLUMPH,
    oracle_id = "bc328acc-8521-4581-88c3-99a7cb2c1cdb",
    scryfall_id = "cdc86e78-8911-4a0d-ba3a-7802f8d991ef",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::DEFENDER.union(KeywordSet::FLYING),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Flumph",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::JELLYFISH],
        power = Some(0),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::DealtDamage(&Filter::This),
        &[
            Effect::draw(1),
            Effect::DrawCardsFor {
                amount: Amount::Fixed(1),
                who: PlayerRel::Chosen
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);
