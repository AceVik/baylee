//! Silent-Chant Zubera — {1}{W} — Creature — Zubera Spirit (1/2)
//! "When this creature dies, you gain 2 life for each Zubera that died this turn."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn silent_chant_zubera() -> CardIndex {
    card_index("8d5a8513-0728-46ff-be72-3aefa07c7658")
}

fn ashen_skin_zubera() -> CardIndex {
    card_index("af9dc302-0345-402f-8e6b-e9706da14bca")
}

fn pyroclasm() -> CardIndex {
    card_index("e4bcd4ea-e7cd-4471-8f3b-18bb51d3d70c")
}

#[test]
fn silent_chant_zubera_gains_2_life_alone_and_scales_with_other_zuberas() {
    let mut e = lk::game(
        44,
        &[silent_chant_zubera()],
        &[],
        &[lightning_bolt()],
        &[],
    );
    let zubera = lk::obj(&e, lk::P0, silent_chant_zubera());
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[zubera], &[]);
    assert_eq!(lk::life(&e, lk::P0), 22);

    let mut e2 = lk::game(
        45,
        &[silent_chant_zubera()],
        &[ashen_skin_zubera()],
        &[pyroclasm()],
        &[],
    );
    lk::float(&mut e2, lk::P0, &[(ManaColor::Red, 1), (ManaColor::Colorless, 1)]);
    cast_with_floating(&mut e2, lk::P0, pyroclasm());
    pass_until(&mut e2, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e2, &[], &[lk::P0]);
    lk::settle(&mut e2);

    assert_eq!(lk::life(&e2, lk::P0), 24);
}
