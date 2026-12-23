//! `cards/enchantments/sagas/mv_3/the_sea_devils.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// On to player 0's next first main phase, where the Saga's next chapter waits.
fn next_main(e: &mut Engine<RegistryLookup>) {
    pass_until(e, |e| e.state().turn.active == P1);
    pass_until(e, |e| {
        e.state().turn.active == P0 && e.state().turn.phase == Phase::FirstMain
    });
}

/// Chapters I and II make two islandwalking Salamanders; in chapter III's
/// turn one that hits a player bites a creature of theirs for as much.
#[test]
fn a_salamander_that_hits_bites_a_creature_that_player_controls() {
    let saga = index::THE_SEA_DEVILS;
    let mut e = kit::game_now(SEED, &[], &[index::HILL_GIANT], &[saga], &[]);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut e, P0, saga);
    kit::settle(&mut e);
    for _ in 0..2 {
        next_main(&mut e);
        kit::settle(&mut e);
    }
    assert!(
        on_battlefield(&e, P0, saga).is_none(),
        "sacrificed after III"
    );
    let tokens: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| e.state().object(*id).unwrap().controller == P0)
        .collect();
    assert_eq!(tokens.len(), 2);
    let life = kit::life(&e, P1);
    kit::attack(&mut e, &tokens[..1]);
    kit::block(&mut e, &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options, vec![giant], "only a creature that player controls");
    kit::aim(&mut e, &[giant], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), life - 2);
    assert_eq!(kit::damage_on(&e, giant), 2);
}
