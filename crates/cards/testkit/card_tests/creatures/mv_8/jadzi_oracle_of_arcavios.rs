//! Jadzi, Oracle of Arcavios, played: a discard saves them, magecraft plays the top card for {1}, and the Journey lays out lands.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ca79cd3f-13ba-4d11-b885-48a504ae69aa")
}

#[test]
fn a_discarded_card_returns_jadzi() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[gray_ogre()], &[]);
    let jadzi = kit::obj(&e, P0, card());
    let ogre = in_hand(&e, P0, gray_ogre()).unwrap();
    activate(&mut e, P0, card(), 0);
    kit::drive(&mut e, &[ogre], true, 0);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, jadzi), Zone::Hand);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Graveyard);
}

/// "Whenever you cast or copy an instant or sorcery spell, reveal the top card of your library."
fn bolt_over(top: CardIndex) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(SEED, &[card()], &[], &[top, lightning_bolt()], &[]);
    let top = hand_to_library_top(&mut e, P0, top);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    kit::announce(&mut e, P0, lightning_bolt(), 0, 0, &[], &[P1]);
    kit::resolve_with(&mut e, &[top]);
    assert_eq!(kit::life(&e, P1), 17);
    (e, top)
}

#[test]
fn a_nonland_card_is_cast_for_one() {
    let (e, top) = bolt_over(gray_ogre());
    assert_eq!(kit::zone_of(&e, top), Zone::Battlefield);
    assert_eq!(
        kit::pool_total(&e, P0),
        0,
        "one for the Bolt, one for the Ogre"
    );
}

#[test]
fn a_land_card_is_put_onto_the_battlefield() {
    let (e, top) = bolt_over(island());
    assert_eq!(kit::zone_of(&e, top), Zone::Battlefield);
    assert_eq!(kit::pool_total(&e, P0), 1, "no mana is asked for a land");
}

#[test]
fn the_journey_puts_lands_down_and_comes_back_with_eight() {
    for (lands, back) in [(6, true), (5, false)] {
        let board = vec![forest(); lands];
        let mut e = kit::game_now(
            SEED,
            &board,
            &[],
            &[card(), island(), island(), gray_ogre()],
            &[],
        );
        let journey = in_hand(&e, P0, card()).unwrap();
        let ogre = in_hand(&e, P0, gray_ogre()).unwrap();
        let mut picks: Vec<ObjectId> = e.state().zones.list(ZoneLocation::Hand(P0)).to_vec();
        picks.retain(|&id| id != journey);
        kit::float(&mut e, P0, &[(ManaColor::Green, 4)]);
        cast_with_floating(&mut e, P0, card());
        if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
            let way = choose_cast_kind(&e, CastModeKind::Face(1));
            e.apply(P0, PlayerAction::ChooseMode(way)).unwrap();
        }
        kit::resolve_with(&mut e, &picks);
        assert_eq!(lands_of(&e, P0).len(), lands + 2);
        assert_eq!(
            kit::zone_of(&e, journey),
            if back { Zone::Hand } else { Zone::Graveyard }
        );
        assert_eq!(
            kit::zone_of(&e, ogre),
            if back { Zone::Graveyard } else { Zone::Hand }
        );
    }
}
