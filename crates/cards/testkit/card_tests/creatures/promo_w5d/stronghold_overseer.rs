#[allow(clippy::wildcard_imports)]
use super::*;

fn stronghold_overseer() -> CardIndex {
    card_index("bb77b63f-e679-463c-b983-4f2a4ef7bafe")
}

fn augur_il_vec() -> CardIndex {
    card_index("34e05dc1-35af-402d-96ae-e249b3738493")
}

#[test]
fn stronghold_overseer_pumps_shadow_and_shrinks_nonshadow_power() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[stronghold_overseer(), grizzly_bears(), swamp(), swamp()],
        )
        .battlefield(1, &[augur_il_vec(), savannah_lions()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let overseer = on_battlefield(&engine, p0, stronghold_overseer()).expect("Overseer out");
    let bear = on_battlefield(&engine, p0, grizzly_bears()).expect("Bear out");
    let augur = on_battlefield(&engine, p1, augur_il_vec()).expect("Augur out");
    let lions = on_battlefield(&engine, p1, savannah_lions()).expect("Lions out");
    assert!(keywords(&engine, overseer).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, overseer).contains(KeywordSet::SHADOW));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, stronghold_overseer(), 0);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, overseer), (6, 5));
    assert_eq!(pt(&engine, augur), (2, 3));
    assert_eq!(pt(&engine, bear), (1, 2));
    assert_eq!(pt(&engine, lions), (1, 1));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, overseer), (5, 5));
    assert_eq!(pt(&engine, bear), (2, 2));
}
