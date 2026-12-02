#[allow(clippy::wildcard_imports)]
use super::*;

fn shinen_of_fury_s_fire() -> CardIndex {
    card_index("5b3b512e-6849-4d2e-9352-a36bc1646a92")
}

#[test]
fn shinen_of_fury_s_fire_has_haste_and_channel_grants_haste() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[forest(), plains(), mountain()])
        .hand(0, &[grizzly_bears(), shinen_of_fury_s_fire()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana_but(&mut engine, p0, Some(mountain()));
    cast_with_floating(&mut engine, p0, grizzly_bears());
    pass_until(&mut engine, stack_is_empty);
    let bear = on_battlefield(&engine, p0, grizzly_bears()).expect("Bear entered this turn");
    assert!(!keywords(&engine, bear).contains(KeywordSet::HASTE));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, shinen_of_fury_s_fire(), 0);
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

    assert!(in_graveyard(&engine, p0, shinen_of_fury_s_fire()).is_some());
    assert!(keywords(&engine, bear).contains(KeywordSet::HASTE));

    let blockers = attack_and_collect_blocks(&mut engine, bear, p1);
    assert!(blockers.is_empty());
}
