//! `cards/creatures/promo_w1a/trap_runner.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn trap_runner() -> CardIndex {
    card_index("730fbd6a-096c-4d25-9372-c05f90088f83")
}

/// Trap Runner ({2}{W}{W} 2/3 Human Soldier):
/// "{T}: Target unblocked attacking creature becomes blocked. Activate only
/// during combat after blockers are declared. (This ability works on creatures
/// that can't be blocked.)"
#[test]
fn trap_runner_activates_only_after_blockers_and_blocks_unblockable_attacker() {
    let mut e = lk::game(
        SEED,
        &[trap_runner(), grizzly_bears()],
        &[index::PHANTOM_WARRIOR, gray_ogre()],
        &[],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, grizzly_bears());
    let warrior = lk::obj(&e, lk::P1, index::PHANTOM_WARRIOR);
    let ogre = lk::obj(&e, lk::P1, gray_ogre());

    assert!(
        !lk::offered(&e, trap_runner(), lk::P0, 0),
        "not activatable in a main phase"
    );

    reach_their_main_phase(&mut e, lk::P1);
    let able = lk::attackers_offered(&mut e);
    assert!(able.contains(&warrior) && able.contains(&ogre));
    e.apply(
        lk::P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (warrior, Defender::Player(lk::P0)),
                (ogre, Defender::Player(lk::P0)),
            ],
        },
    )
    .unwrap();
    // Before blockers are declared (DeclareAttackers step), P0 still cannot activate.
    lk::pass_once(&mut e);
    assert!(
        !lk::offered(&e, trap_runner(), lk::P0, 0),
        "not activatable before blockers are declared"
    );
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    // Block Gray Ogre normally; Phantom Warrior is unblockable and remains unblocked.
    lk::block(&mut e, &[(bears, ogre)]);

    // After blockers are declared, P1 passes priority to P0.
    lk::pass_once(&mut e);
    assert!(lk::offered(&e, trap_runner(), lk::P0, 0));
    activate(&mut e, lk::P0, trap_runner(), 0);
    let options = aim_at(&mut e, lk::P0, warrior);
    assert_eq!(
        options,
        vec![warrior],
        "only the unblocked attacking creature is a legal target (excludes already-blocked Ogre)"
    );
    lk::settle(&mut e);

    lk::through_combat(&mut e);
    assert_eq!(
        lk::life(&e, lk::P0),
        20,
        "Phantom Warrior became blocked and dealt no combat damage to P0"
    );
}
