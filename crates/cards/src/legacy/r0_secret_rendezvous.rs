//! Secret Rendezvous as rules revision 0 plays it: the caster draws all three
//! cards before the target opponent draws, whoever is the active player
//! (fixed in revision 1: both players draw in turn order, CR 121.2c).
//! A verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SECRET_RENDEZVOUS,
    oracle_id = "34b90d3e-f48c-41ff-b3e4-5cab7a9cd597",
    scryfall_id = "9be712b3-14ed-4a73-b3d3-5b76b2c5db64",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Secret Rendezvous",
        mana_cost = mana!("{1}{W}{W}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::draw(3),
            Effect::DrawCardsFor {
                amount: Amount::Fixed(3),
                who: PlayerRel::Chosen
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);
