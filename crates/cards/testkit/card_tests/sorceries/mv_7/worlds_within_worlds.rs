//! Worlds Within Worlds: one board of creatures goes, another comes.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const WORLDS: CardIndex = index::WORLDS_WITHIN_WORLDS;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const ANGEL: CardIndex = index::SERRA_ANGEL;
const ELVES: CardIndex = index::LLANOWAR_ELVES;
const OGRE: CardIndex = index::GRAY_OGRE;
const PIKER: CardIndex = index::GOBLIN_PIKER;
const BOLT: CardIndex = index::LIGHTNING_BOLT;
const ALARM: CardIndex = index::RAISE_THE_ALARM;

fn hand(e: &Engine<RegistryLookup>, seat: PlayerId) -> Vec<ObjectId> {
    let mut hand = e.state().zones.list(ZoneLocation::Hand(seat)).clone();
    hand.sort_unstable();
    hand
}

fn sorted<const N: usize>(mut ids: [ObjectId; N]) -> Vec<ObjectId> {
    ids.sort_unstable();
    ids.to_vec()
}

/// Every creature is exiled, each player in turn chooses from their hand, and
/// what they chose enters at once; then the exiled cards come to their owners'
/// hands, where nobody could have chosen them. Tokens are no cards.
#[test]
fn the_boards_change_places_with_the_hands() {
    let my_hand = [WORLDS, ALARM, ELVES, BOLT, PIKER];
    let mut e = kit::game_now(SEED, &[BEARS], &[ANGEL], &my_hand, &[OGRE, BOLT]);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    kit::cast_at(&mut e, P0, ALARM, &[], &[]);
    let [bears, angel] = [(P0, BEARS), (P1, ANGEL)].map(|(seat, card)| kit::obj(&e, seat, card));
    let [worlds, elves, my_bolt] = [WORLDS, ELVES, BOLT].map(|c| in_hand(&e, P0, c).unwrap());
    let piker = in_hand(&e, P0, PIKER).unwrap();
    let [ogre, their_bolt] = [OGRE, BOLT].map(|c| in_hand(&e, P1, c).unwrap());
    kit::float(&mut e, P0, &[(ManaColor::Green, 6), (ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, WORLDS);

    let (player, mut options) = kit::card_choice(&mut e);
    options.sort_unstable();
    assert_eq!((player, options), (P0, sorted([elves, piker])));
    assert_eq!(
        [bears, angel].map(|id| kit::zone_of(&e, id)),
        [Zone::Exile; 2]
    );
    kit::choose(&mut e, &[elves, piker]);
    assert_eq!(
        kit::zone_of(&e, elves),
        Zone::Hand,
        "it waits for the others"
    );
    assert_eq!(kit::card_choice(&mut e), (P1, vec![ogre]));
    kit::choose(&mut e, &[ogre]);
    kit::settle(&mut e);

    let mut board: Vec<ObjectId> = e.state().battlefield_seen().collect();
    board.sort_unstable();
    assert_eq!(board, sorted([elves, piker, ogre]));
    assert_eq!(e.state().object(ogre).unwrap().controller, P1);
    assert_eq!(hand(&e, P0), sorted([my_bolt, bears]));
    assert_eq!(hand(&e, P1), sorted([their_bolt, angel]));
    assert_eq!(kit::zone_of(&e, worlds), Zone::Exile);
}

/// "Any number": a player may put nothing, and one without a creature card is
/// not asked.
#[test]
fn nobody_has_to_put_anything() {
    let mut e = kit::game_now(SEED, &[BEARS], &[], &[WORLDS, ELVES], &[BOLT]);
    let bears = kit::obj(&e, P0, BEARS);
    let elves = in_hand(&e, P0, ELVES).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Green, 6), (ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, WORLDS);
    assert_eq!(kit::card_choice(&mut e), (P0, vec![elves]));
    kit::choose(&mut e, &[]);
    kit::settle(&mut e);
    assert_eq!(e.state().battlefield_seen().count(), 0);
    assert_eq!(hand(&e, P0), sorted([elves, bears]));
    assert_eq!(kit::cards_in_hand(&e, P1), 1);
}
