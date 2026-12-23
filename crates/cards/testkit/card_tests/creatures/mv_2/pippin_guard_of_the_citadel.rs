//! Pippin, Guard of the Citadel: another creature gains protection from the
//! card type its controller names as the ability resolves.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("25afddd2-6e48-4742-b34e-e3b5def7c0fd")
}

/// Uses the ability on the Bears and names the `nth` type.
fn guarded(nth: usize) -> (Engine<RegistryLookup>, ObjectId) {
    let own = [card(), index::GRIZZLY_BEARS];
    let theirs = [index::HILL_GIANT, index::DARKSTEEL_MYR];
    let hand = [index::GIANT_GROWTH];
    let mut e = kit::game_now(SEED, &own, &theirs, &hand, &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    activate(&mut e, P0, card(), 1);
    kit::aim(&mut e, &[bears], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    let Pending::ChooseCastMode {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, options.len()), (P0, 9));
    e.apply(P0, PlayerAction::ChooseMode(nth)).unwrap();
    kit::settle(&mut e);
    (e, bears)
}

#[test]
fn no_creature_blocks_it_when_creatures_are_named() {
    let (mut e, bears) = guarded(2);
    let offer = kit::attack(&mut e, &[bears]);
    assert!(
        offer
            .iter()
            .all(|o| !kit::may_block(&offer, o.blocker, bears))
    );
}

/// Protection from artifacts: the artifact creature may not block, the Giant may.
#[test]
fn the_type_named_is_the_one_that_counts() {
    let (mut e, bears) = guarded(0);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    let myr = kit::obj(&e, P1, index::DARKSTEEL_MYR);
    let offer = kit::attack(&mut e, &[bears]);
    assert!(kit::may_block(&offer, giant, bears));
    assert!(!kit::may_block(&offer, myr, bears));
}
