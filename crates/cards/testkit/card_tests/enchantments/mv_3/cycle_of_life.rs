//! Cycle of Life, played: a creature is a sprout until your upkeep and comes out stronger.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5941374b-eeb8-4d0e-9367-f7f0f8b79739")
}

#[test]
fn a_creature_cast_this_turn_is_a_sprout_until_your_upkeep() {
    let mut e = kit::game_now(SEED, &[card(), grizzly_bears()], &[], &[gray_ogre()], &[]);
    let cycle = kit::obj(&e, P0, card());
    let bears = kit::obj(&e, P0, grizzly_bears());
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, gray_ogre(), &[], &[]);
    let ogre = kit::obj(&e, P0, gray_ogre());
    let targets = {
        e.apply(
            P0,
            PlayerAction::ActivateAbility {
                source: cycle,
                ability_index: 0,
            },
        )
        .unwrap();
        let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
            panic!("a target, got {:?}", e.pending())
        };
        options.objects.clone()
    };
    assert!(
        targets.contains(&ogre) && !targets.contains(&bears),
        "only the one cast this turn"
    );
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, cycle), Zone::Hand);
    assert_eq!(pt(&e, ogre), (0, 1));
    pass_until(&mut e, |e| {
        e.state().turn.active == P1 && e.state().turn.phase == Phase::SecondMain
    });
    assert_eq!(pt(&e, ogre), (0, 1));
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, ogre), (3, 3), "itself again, with a counter");
}
