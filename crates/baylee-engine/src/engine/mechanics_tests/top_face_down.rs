//! `Effect::ExileTopFaceDown`: "look at the top card of that player's
//! library, then exile it face down. You may play that card for as long as it
//! remains exiled."

use super::*;
use crate::object::Status;
use crate::zone::Zone;
use baylee_cards_dsl::{Amount, ExilePermission, PlayWindow, PlayerRel};

const DRIVER: u32 = 99_821;
const GEM: u32 = 99_822;
const FIELD: u32 = 99_823;

static DRIVE: &[AbilityDef] = &[free(
    &[Effect::ExileTopFaceDown {
        who: PlayerRel::EachOpponent,
        count: Amount::Fixed(2),
        permission: ExilePermission::play(PlayWindow::WhileExiled),
    }],
    None,
)];

/// A creature and a land on top of the other player's library, exiled.
fn table(seed: u64) -> (Bench, [ObjectId; 2]) {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let mut engine = bench_now(
        seed,
        vec![
            plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVE),
            plain(GEM, creature_face("Gem", "{0}", 1, 1), &[]),
            plain(FIELD, face("Field", "{0}", TypeSet::LAND), &[]),
        ],
        [Seat::with(&[DRIVER]), Seat::with(&[GEM, FIELD])],
    );
    to_main(&mut engine, me());
    let cards = [GEM, FIELD].map(|index| the(&engine, ZoneLocation::Battlefield, index));
    for card in cards {
        engine
            .state
            .move_object(
                card,
                ZoneLocation::Library(them()),
                ZonePosition::Top,
                crate::event::Cause::DevCommand,
            )
            .expect("the card goes on top");
    }
    let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
    activate(&mut engine, me(), driver, 0);
    settle(&mut engine, me());
    (engine, cards)
}

/// Both lie face down without a name, for the player who exiled them alone
/// to look at.
#[test]
fn nobody_else_learns_the_cards() {
    let (engine, cards) = table(881);
    for card in cards {
        let card = engine.state().object(card).expect("the card");
        assert_eq!((card.zone, card.owner), (Zone::Exile, them()));
        assert!(card.status.contains(Status::FACE_DOWN));
        assert!(card.characteristics().types.is_empty());
        assert!(card.may_look_at_exile(me()) && !card.may_look_at_exile(them()));
    }
}

/// They are played face up, on a later turn too, and by nobody else.
#[test]
fn the_cards_may_be_played_while_they_are_there() {
    let (mut engine, [gem, field]) = table(882);
    to_main(&mut engine, them());
    let (player, legal) = offer(&engine);
    assert_eq!(player, them());
    assert!(!legal.castable.contains(&gem) && !legal.lands.contains(&field));
    to_main(&mut engine, me());
    engine
        .apply(me(), PlayerAction::PlayLand { card: field })
        .expect("the land may be played");
    engine
        .apply(me(), PlayerAction::CastSpell { card: gem })
        .expect("the creature may be cast");
    settle(&mut engine, me());
    for card in [gem, field] {
        let card = engine.state().object(card).expect("the card");
        assert_eq!((card.zone, card.controller), (Zone::Battlefield, me()));
        assert!(!card.status.contains(Status::FACE_DOWN));
    }
}
