//! Witch-king, Sky Scourge, played: the attacking Wraiths' power is that many cards to play this turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("84137013-7a23-4bc8-b855-04889373fdae")
}

#[test]
fn the_wraiths_total_power_is_exiled_and_playable() {
    let mut e = kit::game_now(SEED, &[card(), bog_wraith(), gray_ogre()], &[], &[], &[]);
    let king = kit::obj(&e, P0, card());
    let wraith = kit::obj(&e, P0, bog_wraith());
    let ogre = kit::obj(&e, P0, gray_ogre());
    let library = e.state().zones.list(ZoneLocation::Library(P0)).len();
    kit::attack(&mut e, &[king, wraith, ogre]);
    kit::settle(&mut e);
    let exiled = e.state().zones.list(ZoneLocation::Exile).to_vec();
    assert_eq!(exiled.len(), 8, "five and three, not the Ogre's two");
    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(P0)).len(),
        library - 8
    );
    kit::through_combat(&mut e);
    e.apply(P0, PlayerAction::PlayLand { card: exiled[0] })
        .unwrap();
    assert_eq!(
        kit::zone_of(&e, exiled[0]),
        Zone::Battlefield,
        "a land from exile"
    );
    kit::next_main(&mut e, P0);
    assert!(
        e.apply(P0, PlayerAction::PlayLand { card: exiled[1] })
            .is_err(),
        "only that turn"
    );
}
