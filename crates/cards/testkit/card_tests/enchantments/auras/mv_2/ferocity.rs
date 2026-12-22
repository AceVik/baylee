//! `cards/enchantments/auras/mv_2/ferocity.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn ferocity() -> CardIndex {
    card_index("1b1a0f35-3126-4b88-90aa-c56e67850a9d")
}

/// Player 0's Ferocity on `host_seat`'s Gray Ogre, which attacks or blocks
/// (`attacks`) and meets the other player's Hill Giant. Stops in the declare
/// blockers step, before the trigger resolves.
fn combat(revision: u16, host_seat: PlayerId, attacks: bool) -> (Engine<RegistryLookup>, ObjectId) {
    let (mine, theirs) = if host_seat == lk::P0 {
        (gray_ogre(), index::HILL_GIANT)
    } else {
        (index::HILL_GIANT, gray_ogre())
    };
    let mut e = lk::game_at(revision, SEED, &[mine], &[theirs], &[ferocity()], &[]);
    let ogre = lk::obj(&e, host_seat, gray_ogre());
    let other = if host_seat == lk::P0 { lk::P1 } else { lk::P0 };
    let giant = lk::obj(&e, other, index::HILL_GIANT);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
    lk::cast_at(&mut e, lk::P0, ferocity(), &[ogre], &[]);
    let attacker_seat = if attacks { host_seat } else { other };
    if attacker_seat == lk::P1 {
        reach_their_main_phase(&mut e, lk::P1);
    }
    let (attacker, blocker) = if attacks {
        (ogre, giant)
    } else {
        (giant, ogre)
    };
    lk::attack(&mut e, &[attacker]);
    lk::block(&mut e, &[(blocker, attacker)]);
    (e, ogre)
}

/// "Enchant creature. Whenever enchanted creature blocks or becomes blocked,
/// you may put a +1/+1 counter on it." Both halves, on a creature of yours or
/// of the opponent's: the Aura's controller decides.
#[test]
fn ferocity_grows_the_enchanted_creature_that_blocks_or_is_blocked() {
    for host_seat in [lk::P0, lk::P1] {
        for attacks in [true, false] {
            let (mut e, ogre) = combat(RULES_REVISION, host_seat, attacks);
            assert_eq!(lk::until_asked(&mut e), lk::P0, "you may");
            lk::yes_no(&mut e, true);
            pass_until(&mut e, stack_is_empty);
            assert_eq!(pt(&e, ogre), (3, 3), "one counter, {host_seat:?} {attacks}");
        }
    }

    let (mut e, ogre) = combat(RULES_REVISION, lk::P0, true);
    lk::until_asked(&mut e);
    lk::yes_no(&mut e, false);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, ogre), (2, 2), "declined");
}

/// Below revision 6 it triggered on a block and not on becoming blocked.
#[test]
fn ferocity_did_nothing_for_a_blocked_attacker_before() {
    let (mut e, _) = combat(5, lk::P1, false);
    assert_eq!(lk::until_asked(&mut e), lk::P0);
    let (mut e, ogre) = combat(5, lk::P0, true);
    assert!(stack_is_empty(&e), "nothing triggered");
    lk::pass_once(&mut e);
    assert_eq!(pt(&e, ogre), (2, 2));
}
