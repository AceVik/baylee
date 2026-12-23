//! Furious Rise: a card each end step beside a creature of power 4, playable
//! until the next.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("52b3a979-3b93-4441-9237-0c8a754e5523")
}

/// "At the beginning of your end step, if you control a creature with power 4
/// or greater, exile the top card of your library. You may play that card
/// until you exile another card with this enchantment."
#[test]
fn a_card_each_end_step_playable_until_the_next() {
    let mut e = kit::game_now(SEED, &[card(), serra_angel()], &[], &[], &[]);
    let first = kit::put_on_top(&mut e, P0, forest());
    kit::to_step(&mut e, P0, Step::End);
    pass_until(&mut e, |e| kit::zone_of(e, first) == Zone::Exile);
    kit::next_main(&mut e, P0);
    let lands = |e: &Engine<RegistryLookup>| match e.pending() {
        Pending::Priority { legal, .. } => legal.lands.clone(),
        other => panic!("priority, got {other:?}"),
    };
    assert!(lands(&e).contains(&first), "my next turn");
    let second = kit::put_on_top(&mut e, P0, forest());
    kit::to_step(&mut e, P0, Step::End);
    pass_until(&mut e, |e| kit::zone_of(e, second) == Zone::Exile);
    kit::next_main(&mut e, P0);
    assert!(
        !lands(&e).contains(&first),
        "another card was exiled with it"
    );
    assert!(lands(&e).contains(&second));
}

/// Without a creature of power 4 the end step passes, and a creature of the
/// opponent's does not help.
#[test]
fn it_needs_a_creature_of_power_four() {
    let mut e = kit::game_now(SEED, &[card(), gray_ogre()], &[serra_angel()], &[], &[]);
    let top = kit::put_on_top(&mut e, P0, forest());
    reach_their_main_phase(&mut e, P1);
    assert_eq!(kit::zone_of(&e, top), Zone::Library);
}
