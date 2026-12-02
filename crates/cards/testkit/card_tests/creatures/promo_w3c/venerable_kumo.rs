//! Venerable Kumo — {4}{G} — Creature — Spirit (2/3)
//! "Reach; Soulshift 4"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn venerable_kumo() -> CardIndex {
    card_index("3910a155-89dc-45fe-98ec-762e8e42f052")
}

fn rootrunner() -> CardIndex {
    card_index("9c83c32e-798e-40aa-9bb6-6ef5500d273b")
}

#[test]
fn venerable_kumo_blocks_flying_with_reach_and_triggers_soulshift_4() {
    let mut e = lk::game(
        55,
        &[venerable_kumo()],
        &[wind_drake()],
        &[rootrunner(), venerable_kumo(), lightning_bolt()],
        &[],
    );
    let kumo = lk::obj(&e, lk::P0, venerable_kumo());
    let drake = lk::obj(&e, lk::P1, wind_drake());
    let gy_runner = hand_to_graveyard(&mut e, lk::P0, rootrunner());
    let gy_kumo = hand_to_graveyard(&mut e, lk::P0, venerable_kumo());

    assert!(keywords(&e, kumo).contains(KeywordSet::REACH));

    reach_their_main_phase(&mut e, lk::P1);
    let blocks = lk::attack(&mut e, &[drake]);
    assert!(lk::may_block(&blocks, kumo, drake));
    lk::block(&mut e, &[(kumo, drake)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, wind_drake()).is_some());
    assert!(on_battlefield(&e, lk::P0, venerable_kumo()).is_some());

    reach_their_main_phase(&mut e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[kumo], &[]);
    lk::settle(&mut e);

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Soulshift 4 target prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&gy_runner));
    assert!(!options.contains(&gy_kumo));
    lk::aim(&mut e, &[gy_runner], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert!(in_hand(&e, lk::P0, rootrunner()).is_some());
}
