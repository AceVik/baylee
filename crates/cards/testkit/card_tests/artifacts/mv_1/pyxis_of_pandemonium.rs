//! Pyxis of Pandemonium: nobody knows what it holds until it is opened.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4b746fe1-4c11-4dfd-bdc9-edd394478861")
}

/// "{T}: Each player exiles the top card of their library face down." "{7},
/// {T}, Sacrifice this artifact: Each player turns face up all cards they own
/// exiled with this artifact, then puts all permanent cards among them onto
/// the battlefield."
#[test]
fn the_permanent_cards_enter_under_their_owners_control() {
    let (ogre, bolt) = (index::GRAY_OGRE, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt], &[ogre]);
    let spell = kit::put_on_top(&mut e, P0, bolt);
    let creature = kit::put_on_top(&mut e, P1, ogre);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    for id in [spell, creature] {
        let object = e.state().object(id).unwrap();
        assert_eq!(object.zone, Zone::Exile);
        assert_eq!(
            [P0, P1].map(|p| object.may_look_at_exile(p)),
            [false, false]
        );
    }
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Red, 7)]);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    let entered = e.state().object(creature).unwrap();
    assert_eq!((entered.zone, entered.controller), (Zone::Battlefield, P1));
    let left = e.state().object(spell).unwrap();
    assert_eq!(left.zone, Zone::Exile, "an instant is no permanent card");
    assert!(
        !left
            .status
            .contains(baylee_engine::object::Status::FACE_DOWN)
    );
}
