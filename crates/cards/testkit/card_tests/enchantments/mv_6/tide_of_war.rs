//! Tide of War, played: one flip a combat, and it takes one whole side of the blocks.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("cb14b713-55e9-40cb-b769-6abe8e359580")
}

#[test]
fn the_flip_takes_every_blocker_or_every_blocked_creature() {
    let mut sides = [0_u32; 2];
    for seed in 1..=12 {
        let mut e = kit::game_now(
            seed,
            &[
                card(),
                index::CRAW_WURM,
                index::CENTAUR_COURSER,
                gray_ogre(),
            ],
            &[index::AEGIS_TURTLE, grizzly_bears(), llanowar_elves()],
            &[],
            &[],
        );
        let mine = [index::CRAW_WURM, index::CENTAUR_COURSER].map(|c| kit::obj(&e, P0, c));
        let free = kit::obj(&e, P0, gray_ogre());
        let theirs = [index::AEGIS_TURTLE, grizzly_bears()].map(|c| kit::obj(&e, P1, c));
        let home = kit::obj(&e, P1, llanowar_elves());
        kit::attack(&mut e, &[mine[0], mine[1], free]);
        kit::block(&mut e, &[(theirs[0], mine[0]), (theirs[1], mine[1])]);
        kit::settle(&mut e);
        let gone = |ids: [ObjectId; 2]| ids.map(|id| kit::zone_of(&e, id) == Zone::Graveyard);
        let (attackers, blockers) = (gone(mine), gone(theirs));
        assert_eq!(attackers[0], attackers[1], "one flip for all blocks");
        assert_eq!(blockers, attackers.map(|dead| !dead));
        assert_eq!(kit::zone_of(&e, free), Zone::Battlefield, "unblocked");
        assert_eq!(kit::zone_of(&e, home), Zone::Battlefield, "it stayed home");
        sides[usize::from(attackers[0])] += 1;
    }
    assert!(
        sides[0] > 0 && sides[1] > 0,
        "both faces of the coin: {sides:?}"
    );
}
