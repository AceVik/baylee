//! `crates/cards/sets/2006/src/gpt/martyred_rusalka.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn martyred_rusalka() -> CardIndex {
    card_index("21bf5ae1-d7a0-406d-88fd-009dfa919096")
}

/// Martyred Rusalka ({W} 1/1 Spirit):
/// "{W}, Sacrifice a creature: Target creature can't attack this turn."
#[test]
fn martyred_rusalka_sacrifices_creature_to_stop_attacker_until_eot() {
    let mut e = lk::game(
        SEED,
        &[martyred_rusalka(), index::LANTERN_KAMI],
        &[index::HILL_GIANT, index::GRIZZLY_BEARS],
        &[],
        &[],
    );
    let kami = lk::obj(&e, lk::P0, index::LANTERN_KAMI);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    // On P1's main phase (before combat), P1 passes priority -> P0 stops Hill Giant from attacking.
    reach_their_main_phase(&mut e, lk::P1);
    lk::pass_once(&mut e);

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    activate(&mut e, lk::P0, martyred_rusalka(), 0);
    lk::aim(&mut e, &[giant], &[]);
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&kami));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![kami],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, kami), Zone::Graveyard);
    let attackers = lk::attackers_offered(&mut e);
    assert!(
        !attackers.contains(&giant),
        "Hill Giant cannot attack this turn"
    );
    assert!(attackers.contains(&bears), "Grizzly Bears can still attack");
}
