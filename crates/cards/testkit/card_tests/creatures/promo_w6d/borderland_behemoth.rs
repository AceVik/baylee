//! Behavioral tests for Borderland Behemoth.

#[allow(clippy::wildcard_imports)]
use super::*;

fn borderland_behemoth() -> CardIndex {
    card_index("378a78d8-9001-4aa5-a66b-2aca27fa8180")
}

fn boldwyr_heavyweights() -> CardIndex {
    card_index("6fb45c80-0b6a-4283-a8e6-185b8e4bc756")
}

#[test]
fn borderland_behemoth_counts_each_other_giant_you_control_only() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[borderland_behemoth(), boldwyr_heavyweights()])
        .battlefield(1, &[boldwyr_heavyweights()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let behemoth = on_battlefield(&engine, p0, borderland_behemoth()).expect("behemoth on board");
    let ally_giant = on_battlefield(&engine, p0, boldwyr_heavyweights()).expect("ally giant");

    // 4/4 base + +4/+4 for one other Giant you control = 8/8 (ignores self and opponent's Giant).
    assert!(keywords(&engine, behemoth).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&engine, behemoth), (8, 8));

    kill(&mut engine, ally_giant);
    assert_eq!(pt(&engine, behemoth), (4, 4));
}
