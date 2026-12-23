//! Savior of Ollenbock, played: every lesson takes a creature away, from play or from a grave, until the Savior goes.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1857dc32-8ff1-4519-b1ca-480a5c2d3b3c")
}

#[test]
fn what_training_exiled_comes_back_together() {
    let mut e = kit::game_now(
        SEED,
        &[card(), index::CENTAUR_COURSER, craw_wurm()],
        &[gray_ogre()],
        &[lightning_bolt(), index::BATTLEGROWTH],
        &[grizzly_bears()],
    );
    let bears = kit::into_graveyard(&mut e, P1, grizzly_bears());
    let [savior, courser, wurm] =
        [card(), index::CENTAUR_COURSER, craw_wurm()].map(|c| kit::obj(&e, P0, c));
    let ogre = kit::obj(&e, P1, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P0, index::BATTLEGROWTH, &[savior], &[]);
    kit::attack(&mut e, &[courser]);
    kit::settle(&mut e);
    assert_eq!(
        kit::zone_of(&e, ogre),
        Zone::Battlefield,
        "a counter from elsewhere is no training"
    );
    for prey in [ogre, bears] {
        kit::next_main(&mut e, P0);
        kit::attack(&mut e, &[savior, wurm]);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
            unreachable!()
        };
        assert!(!options.contains(&savior), "another creature");
        kit::aim(&mut e, &[prey], &[]);
        kit::settle(&mut e);
        assert_eq!(kit::zone_of(&e, prey), Zone::Exile);
    }
    assert_eq!(pt(&e, savior), (4, 5));
    kit::next_main(&mut e, P0);
    e.dev_state_mut(P0)
        .unwrap()
        .move_object(
            savior,
            ZoneLocation::Graveyard(P0),
            baylee_engine::zone::ZonePosition::Top,
            baylee_engine::event::Cause::Effect,
        )
        .unwrap();
    e.refresh_offer();
    kit::pass_once(&mut e);
    kit::settle(&mut e);
    assert_eq!(
        [ogre, bears].map(|id| kit::zone_of(&e, id)),
        [Zone::Battlefield, Zone::Battlefield]
    );
    assert_eq!(
        e.state().object(bears).unwrap().controller,
        P1,
        "under its owner's control"
    );
}
