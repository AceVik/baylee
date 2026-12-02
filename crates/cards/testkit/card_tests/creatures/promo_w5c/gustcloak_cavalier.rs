//! `cards/sets/2006/src/tsp/gustcloak_cavalier.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn gustcloak_cavalier() -> CardIndex {
    card_index("2e818d7e-169c-4909-969e-42e9f5d5c08a")
}

#[test]
fn gustcloak_cavalier_taps_on_attack_and_untaps_out_of_combat_when_blocked() {
    let mut e = lk::game(
        SEED,
        &[gustcloak_cavalier()],
        &[serra_angel(), shivan_dragon()],
        &[],
        &[],
    );
    let cav = lk::obj(&e, lk::P0, gustcloak_cavalier());
    let angel = lk::obj(&e, lk::P1, serra_angel());
    let dragon = lk::obj(&e, lk::P1, shivan_dragon());

    lk::attackers_offered(&mut e);
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(cav, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[angel], &[]);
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
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(lk::tapped(&e, angel), "attack trigger tapped Serra Angel");

    // Blocked by 5/5 Shivan Dragon -> Flanking shrinks Dragon to 4/4, and Gustcloak's
    // BecomesBlocked trigger untaps Cavalier and removes it from combat so it lives!
    lk::block(&mut e, &[(dragon, cav)]);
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
    lk::through_combat(&mut e);

    assert!(on_battlefield(&e, lk::P0, gustcloak_cavalier()).is_some());
    assert!(!lk::tapped(&e, cav), "untapped and removed from combat");
    assert_eq!(pt(&e, dragon), (4, 4), "flanking still shrunk blocker");
}
