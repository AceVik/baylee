//! Cleaver Skaab: one Zombie goes in, two come out.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9fa66e03-7b20-43f6-8c53-1ce18169c382")
}

/// "{3}, {T}, Sacrifice another Zombie: Create two tokens that are copies of
/// the sacrificed creature." A counter it had is not copied.
#[test]
fn two_copies_of_the_sacrificed_zombie() {
    let (zombie, ogre) = (index::SCATHE_ZOMBIES, index::GRAY_OGRE);
    let mut e = kit::game_now(SEED, &[card(), zombie, ogre], &[], &[], &[]);
    let victim = kit::obj(&e, P0, zombie);
    kit::set_counters(&mut e, victim, CounterKind::P1P1, 1);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    activate(&mut e, P0, card(), 0);
    // Neither the Skaab nor the ogre is another Zombie.
    kit::drive(&mut e, &[victim], true, 0);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, victim), Zone::Graveyard);
    let copies = tokens_of(&e, P0);
    assert_eq!(copies.len(), 2);
    for copy in copies {
        let seen = e.state().object(copy).unwrap().characteristics();
        assert_eq!((seen.name, pt(&e, copy)), ("Scathe Zombies", (2, 2)));
    }
}

/// The Skaab itself is a Zombie, but not another one.
#[test]
fn alone_it_has_nobody_to_cut_up() {
    let mut e = kit::game_now(SEED, &[card(), index::GRAY_OGRE], &[], &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    assert!(!kit::offered(&e, card(), P0, 0));
}
