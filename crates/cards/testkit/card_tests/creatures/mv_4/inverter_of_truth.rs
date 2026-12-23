//! Inverter of Truth: the library goes face down to exile, and the graveyard
//! becomes the library.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("941350ba-30e2-4549-865f-ca1bd7626782")
}

/// "Exile all cards from your library face down, then shuffle all cards from
/// your graveyard into your library." Nobody may look at the exiled cards.
#[test]
fn the_graveyard_takes_the_librarys_place() {
    let (ogre, bears) = (index::GRAY_OGRE, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), ogre, bears], &[]);
    let buried = [
        kit::into_graveyard(&mut e, P0, ogre),
        kit::into_graveyard(&mut e, P0, bears),
    ];
    let library = e.state().zones.list(ZoneLocation::Library(P0)).clone();
    let theirs = e.state().zones.list(ZoneLocation::Library(P1)).len();
    assert!(library.len() > 2);
    kit::float(&mut e, P0, &[(ManaColor::Black, 4)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    for id in library {
        let object = e.state().object(id).unwrap();
        assert_eq!(object.zone, Zone::Exile);
        assert!(
            object
                .status
                .contains(baylee_engine::object::Status::FACE_DOWN)
        );
        assert_eq!(
            [P0, P1].map(|p| object.may_look_at_exile(p)),
            [false, false]
        );
    }
    let mut now = e.state().zones.list(ZoneLocation::Library(P0)).clone();
    now.sort_unstable();
    let mut buried = buried.to_vec();
    buried.sort_unstable();
    assert_eq!(now, buried);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(P1)).len(),
        theirs
    );
    let inverter = e.state().object(kit::obj(&e, P0, card())).unwrap();
    assert!(inverter.characteristics().colors.is_empty(), "devoid");
}
