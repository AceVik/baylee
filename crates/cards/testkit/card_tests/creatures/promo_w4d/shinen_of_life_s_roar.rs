#[allow(clippy::wildcard_imports)]
use super::*;

fn shinen_of_life_s_roar() -> CardIndex {
    card_index("7b9b3347-a374-40fd-a12a-73187225194e")
}

#[test]
fn shinen_of_life_s_roar_lures_all_able_blockers() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[shinen_of_life_s_roar()])
        .battlefield(1, &[grizzly_bears(), savannah_lions()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let shinen = on_battlefield(&engine, p0, shinen_of_life_s_roar()).expect("Shinen out");
    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear out");
    let lions = on_battlefield(&engine, p1, savannah_lions()).expect("Lions out");

    let blockers = attack_and_collect_blocks(&mut engine, shinen, p1);
    assert_eq!(blockers.len(), 2);

    assert!(
        engine
            .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
            .is_err(),
        "skipping blocks when able must be rejected"
    );
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(bear, shinen)],
                },
            )
            .is_err(),
        "leaving Lions out must be rejected"
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(bear, shinen), (lions, shinen)],
            },
        )
        .expect("blocking with all able creatures succeeds");
}

#[test]
fn shinen_of_life_s_roar_channel_lures_all_able_blockers_onto_target() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[grizzly_bears(), forest(), forest(), forest(), forest()],
        )
        .battlefield(1, &[savannah_lions()])
        .hand(0, &[shinen_of_life_s_roar()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bear = on_battlefield(&engine, p0, grizzly_bears()).expect("Bear out");
    let lions = on_battlefield(&engine, p1, savannah_lions()).expect("Lions out");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, shinen_of_life_s_roar(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, shinen_of_life_s_roar()).is_some());

    let blockers = attack_and_collect_blocks(&mut engine, bear, p1);
    assert_eq!(blockers.len(), 1);
    assert!(
        engine
            .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
            .is_err(),
        "channeled creature must be blocked by Lions"
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(lions, bear)],
            },
        )
        .unwrap();
}
