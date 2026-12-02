//! `cards/creatures/mrd/rustmouth_ogre.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn rustmouth_ogre() -> CardIndex {
    card_index("0a64b683-7017-44cb-923f-b512fe3886f6")
}

/// Rustmouth Ogre ({4}{R}{R} 5/4 Ogre):
/// "Whenever this creature deals combat damage to a player, you may destroy
/// target artifact that player controls."
#[test]
fn rustmouth_ogre_may_destroy_defender_artifact_on_combat_damage() {
    let mut e = lk::game(
        SEED,
        &[rustmouth_ogre(), sol_ring()],
        &[sol_ring()],
        &[],
        &[],
    );
    let ogre = lk::obj(&e, lk::P0, rustmouth_ogre());
    let p0_ring = lk::obj(&e, lk::P0, sol_ring());
    let p1_ring = lk::obj(&e, lk::P1, sol_ring());
    assert_eq!(pt(&e, ogre), (5, 4));

    let _ = lk::attack(&mut e, &[ogre]);
    lk::block(&mut e, &[]);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert!(options.contains(&p1_ring));
    assert!(!options.contains(&p0_ring));
    lk::aim(&mut e, &[p1_ring], &[]);

    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 15);
    assert!(in_graveyard(&e, lk::P1, sol_ring()).is_some());
    assert_eq!(lk::zone_of(&e, p0_ring), Zone::Battlefield);
}
