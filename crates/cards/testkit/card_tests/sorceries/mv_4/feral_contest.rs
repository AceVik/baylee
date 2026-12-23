//! Feral Contest: your creature grows and another creature has to block it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("efbb5b87-d175-477e-a490-85dd98b62de6")
}

/// "Put a +1/+1 counter on target creature you control. Another target
/// creature blocks it this turn if able."
#[test]
fn the_other_creature_has_to_block_the_grown_one() {
    let (bears, ogre, giant) = (index::GRIZZLY_BEARS, index::GRAY_OGRE, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[bears, ogre], &[giant], &[card()], &[]);
    let (grown, free) = (kit::obj(&e, P0, bears), kit::obj(&e, P0, ogre));
    let blocker = kit::obj(&e, P1, giant);
    kit::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[blocker], &[]);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("target creature you control: {:?}", e.pending());
    };
    assert!(
        options.contains(&grown) && !options.contains(&blocker),
        "{options:?}"
    );
    kit::aim(&mut e, &[grown], &[]);
    kit::settle(&mut e);
    assert_eq!((pt(&e, grown), pt(&e, blocker)), ((3, 3), (3, 3)));
    kit::must_be_blocked(&mut e, grown, free, blocker);
}
