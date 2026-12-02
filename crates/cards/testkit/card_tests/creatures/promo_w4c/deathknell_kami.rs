//! Deathknell Kami — {1}{B} — Creature — Spirit (0/1)
//! "Flying; {2}: This creature gets +1/+1 until end of turn. Sacrifice it at the beginning
//!  of the next end step. Soulshift 1"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn deathknell_kami() -> CardIndex {
    card_index("4d324f8c-2139-4910-b3c3-731a2e820d6b")
}

fn glitterfang() -> CardIndex {
    card_index("226dca3d-9da3-4c3f-89d0-67264fd19c51")
}

#[test]
fn deathknell_kami_pumps_sacrifices_at_end_step_and_triggers_soulshift_1() {
    let mut e = lk::game(
        12,
        &[deathknell_kami()],
        &[],
        &[glitterfang()],
        &[],
    );
    let kami = lk::obj(&e, lk::P0, deathknell_kami());
    let fang = hand_to_graveyard(&mut e, lk::P0, glitterfang());
    assert!(keywords(&e, kami).contains(KeywordSet::FLYING));

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    lk::use_ability(&mut e, lk::P0, deathknell_kami(), 1, &[], &[]);
    assert_eq!(pt(&e, kami), (1, 2));

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Soulshift 1 target prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&fang));
    lk::aim(&mut e, &[fang], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    reach_their_main_phase(&mut e, lk::P1);

    assert!(in_graveyard(&e, lk::P0, deathknell_kami()).is_some());
    assert!(in_hand(&e, lk::P0, glitterfang()).is_some());
}
