//! Ogre Geargrabber: it fights with the opponent's Equipment, which is let go
//! as the turn ends.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a483b1fd-751a-447e-8e4f-a54b1c194d2c")
}

/// "Gain control of target Equipment an opponent controls until end of turn.
/// Attach it to this creature. When you lose control of that Equipment,
/// unattach it."
#[test]
fn it_attacks_with_their_equipment_and_lets_go_of_it() {
    let sword = index::SHORT_SWORD;
    let mut e = kit::game_now(SEED, &[card(), sword], &[sword], &[], &[]);
    let (ogre, theirs) = (kit::obj(&e, P0, card()), kit::obj(&e, P1, sword));
    let able = kit::attackers_offered(&mut e);
    assert!(able.contains(&ogre));
    let attackers = vec![(ogre, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target was expected, got {:?}", e.pending())
    };
    assert_eq!(options, [theirs], "only an opponent's");
    kit::aim(&mut e, &[theirs], &[]);
    kit::settle(&mut e);
    let object = |e: &Engine<RegistryLookup>| {
        let o = e.state().object(theirs).unwrap();
        (o.controller, o.attached_to)
    };
    assert_eq!(object(&e), (P0, Some(ogre)));
    assert_eq!(pt(&e, ogre), (5, 5));
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 15);
    pass_until(&mut e, |e| e.state().turn.active == P1 && stack_is_empty(e));
    assert_eq!(object(&e), (P1, None), "back, and on nobody");
    assert_eq!(pt(&e, ogre), (4, 4));
}
