//! `cards/sets/2008/src/eve/dominus_of_fealty.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn dominus_of_fealty() -> CardIndex {
    card_index("f5e18b27-c5cc-4f5e-b767-4b1b43e00fd0")
}

#[test]
fn dominus_of_fealty_steals_untaps_and_grants_haste_until_eot() {
    let mut e = lk::game(SEED, &[dominus_of_fealty()], &[shivan_dragon()], &[], &[]);
    let dragon = lk::obj(&e, lk::P1, shivan_dragon());

    // Tap P1's Shivan Dragon by attacking on P1's turn.
    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &[dragon]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert!(lk::tapped(&e, dragon));

    // P0 upkeep: Dominus steals tapped Dragon, untaps it, and gives it haste.
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[dragon], &[]);
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            }
        )
    });
    lk::yes_no(&mut e, true);
    reach_their_main_phase(&mut e, lk::P0);

    assert_eq!(e.state().object(dragon).unwrap().controller, lk::P0);
    assert!(!lk::tapped(&e, dragon));
    assert!(keywords(&e, dragon).contains(KeywordSet::HASTE));

    let _ = lk::attack(&mut e, &[dragon]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 15);

    // Control returns to P1 at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(e.state().object(dragon).unwrap().controller, lk::P1);
    assert!(!keywords(&e, dragon).contains(KeywordSet::HASTE));
}
