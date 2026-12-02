//! Behavioral tests for Kithkin Spellduster.

#[allow(clippy::wildcard_imports)]
use super::*;

fn kithkin_spellduster() -> CardIndex {
    card_index("de8beb92-234b-4684-9185-c7077c8a5133")
}

#[test]
fn kithkin_spellduster_destroys_enchantment_and_persists_once() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[kithkin_spellduster(), plains(), plains()])
        .battlefield(1, &[levitation(), sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let duster = on_battlefield(&engine, p0, kithkin_spellduster()).expect("duster on board");
    let ench = on_battlefield(&engine, p1, levitation()).expect("enchantment on board");
    let artifact = on_battlefield(&engine, p1, sol_ring()).expect("artifact on board");
    assert!(keywords(&engine, duster).contains(KeywordSet::FLYING));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, kithkin_spellduster(), 0);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected enchantment target choice");
    };
    assert!(options.contains(&ench));
    assert!(
        !options.contains(&artifact),
        "cannot target non-enchantment"
    );
    aim_at(&mut engine, p0, ench);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, levitation()).is_some());
    assert!(on_battlefield(&engine, p1, levitation()).is_none());

    let persisted = on_battlefield(&engine, p0, kithkin_spellduster()).expect("duster persisted");
    assert_eq!(counters_on(&engine, persisted, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, persisted), (1, 2));

    // Dying a second time with a -1/-1 counter leaves it in the graveyard.
    kill(&mut engine, persisted);
    assert!(on_battlefield(&engine, p0, kithkin_spellduster()).is_none());
    assert!(in_graveyard(&engine, p0, kithkin_spellduster()).is_some());
}
