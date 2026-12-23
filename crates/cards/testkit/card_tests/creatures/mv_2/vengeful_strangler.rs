//! Vengeful Strangler: dead, it strangles a creature of an opponent, who
//! sacrifices each upkeep.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ffc1fe11-0ecb-4497-a266-0817c79477e9")
}

/// "When this creature dies, return it to the battlefield transformed under
/// your control attached to target creature or planeswalker an opponent
/// controls." "At the beginning of your upkeep, enchanted permanent's
/// controller sacrifices a nonland permanent of their choice, then that player
/// loses 1 life."
#[test]
fn it_strangles_until_its_host_is_what_goes() {
    let (bears, ogre) = (index::GRIZZLY_BEARS, index::GRAY_OGRE);
    let mut e = kit::game_now(SEED, &[card(), bears], &[bears, ogre], &[], &[]);
    let (strangler, mine) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, bears));
    let (theirs, host) = (kit::obj(&e, P1, bears), kit::obj(&e, P1, ogre));
    bury(&mut e, &[strangler]);
    kit::pass_once(&mut e);
    let offered = pass_until_targets(&mut e, P0);
    assert!(!offered.contains(&mine), "an opponent's");
    kit::aim(&mut e, &[host], &[]);
    kit::settle(&mut e);
    let grasp = e.state().object(strangler).unwrap();
    assert_eq!(
        (grasp.attached_to, grasp.face_index, grasp.controller),
        (Some(host), 1, P0)
    );
    pass_until(&mut e, |e| e.state().turn.active == P1);
    let (asked, offered) = kit::card_choice(&mut e);
    assert_eq!((asked, e.state().turn.active, offered.len()), (P1, P0, 2));
    kit::choose(&mut e, &[theirs]);
    kit::settle(&mut e);
    assert_eq!(
        (kit::zone_of(&e, theirs), kit::life(&e, P1)),
        (Zone::Graveyard, 19)
    );
    pass_until(&mut e, |e| e.state().turn.active == P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. }) || kit::life(e, P1) == 18
    });
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        kit::choose(&mut e, &[host]);
        kit::settle(&mut e);
    }
    assert_eq!(kit::zone_of(&e, host), Zone::Graveyard);
    assert_eq!(
        kit::life(&e, P1),
        18,
        "that player, whatever they sacrificed"
    );
}
