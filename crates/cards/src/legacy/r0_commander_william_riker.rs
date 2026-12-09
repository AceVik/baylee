//! Commander William Riker as rules revision 0 plays it.
//! "You and target opponent each draw" is two instructions, the controller
//! drawing first (fixed in revision 1: one instruction, the active player
//! first, CR 121.2c). A verbatim copy of the definition from before the fix,
//! so a record from before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::COMMANDER_WILLIAM_RIKER,
    oracle_id = "cef73cb5-88c2-43cd-8648-1baca085b8a4",
    scryfall_id = "2b78058a-8434-4b0a-9c69-56c9bcdda65a",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::VIGILANCE.union(KeywordSet::HASTE),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Commander William Riker",
        mana_cost = mana!("{1}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::OFFICER],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[activated!(
        cost!("{1}", TapSelf),
        &[
            Effect::draw(2),
            Effect::DrawCardsFor {
                amount: Amount::Fixed(2),
                who: PlayerRel::Chosen
            }
        ],
        target = Some(TargetSpec::AnyOpponent)
    ),],
);
