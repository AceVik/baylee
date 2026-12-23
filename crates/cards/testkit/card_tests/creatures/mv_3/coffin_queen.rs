//! Coffin Queen, played: her servant lasts as long as she lies still and is yours.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c19ec6aa-aadd-4767-b695-384fd07b4ded")
}

fn raised() -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let mut e = kit::game_now(SEED, &[card()], &[], &[lightning_bolt()], &[gray_ogre()]);
    let queen = kit::obj(&e, P0, card());
    let ogre = kit::into_graveyard(&mut e, P1, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    kit::use_ability(&mut e, P0, card(), 1, &[ogre], &[]);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Battlefield);
    assert_eq!(e.state().object(ogre).unwrap().controller, P0);
    (e, queen, ogre)
}

#[test]
fn untapping_her_exiles_the_servant() {
    let (mut e, queen, ogre) = raised();
    pass_until(&mut e, |e| {
        e.state().turn.active == P1 && e.state().turn.phase == Phase::SecondMain
    });
    assert_eq!(kit::zone_of(&e, ogre), Zone::Battlefield);
    for keep in [true, false] {
        pass_until(&mut e, |e| {
            matches!(
                e.pending(),
                Pending::YesNo { .. } | Pending::ChooseCards { .. }
            ) && e.state().turn.active == P0
        });
        match e.pending().clone() {
            Pending::YesNo { player, .. } => e
                .apply(player, PlayerAction::YesNo(keep))
                .map(|_| ())
                .unwrap(),
            _ => kit::choose(&mut e, if keep { &[queen][..] } else { &[] }),
        }
        pass_until(&mut e, |e| {
            e.state().turn.phase == Phase::FirstMain && stack_is_empty(e)
        });
        let expected = if kit::tapped(&e, queen) {
            Zone::Battlefield
        } else {
            Zone::Exile
        };
        assert_eq!(kit::zone_of(&e, ogre), expected);
        if expected == Zone::Exile {
            return;
        }
        pass_until(&mut e, |e| e.state().turn.active == P1);
    }
    panic!("she never untapped");
}

#[test]
fn her_death_exiles_the_servant() {
    let (mut e, queen, ogre) = raised();
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, lightning_bolt(), &[queen], &[]);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Exile);
}
