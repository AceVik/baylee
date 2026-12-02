#[allow(clippy::wildcard_imports)]
use super::*;

fn aurochs_herd() -> CardIndex {
    card_index("b07bd1cd-4000-4e6b-b16b-283c76593377")
}

#[test]
fn aurochs_herd_etb_tutors_an_aurochs_into_hand() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(); 6])
        .hand(0, &[aurochs_herd(), aurochs()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let tucked = hand_to_library_top(&mut engine, p0, aurochs());
    cast_from_hand(&mut engine, p0, aurochs_herd());
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            }
        )
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected SearchLibrary ChooseCards prompt");
    };
    assert!(options.contains(&tucked));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![tucked],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, aurochs_herd()).is_some());
    assert!(in_hand(&engine, p0, aurochs()).is_some());
}

#[test]
fn aurochs_herd_pumps_when_attacking_alongside_another_aurochs_and_tramples() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[aurochs_herd(), aurochs()])
        .battlefield(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let herd = on_battlefield(&engine, p0, aurochs_herd()).expect("Aurochs Herd out");
    let other = on_battlefield(&engine, p0, aurochs()).expect("Aurochs out");
    let elves = on_battlefield(&engine, p1, llanowar_elves()).expect("Llanowar Elves out");
    assert!(keywords(&engine, herd).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&engine, herd), (4, 4));

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(herd, Defender::Player(p1)), (other, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert_eq!(pt(&engine, herd), (5, 4));

    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(elves, herd)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());
    // 5/4 Herd tramples 4 over the 1/1 Elf; attacking Aurochs also becomes 3/3.
    assert_eq!(engine.state().players[1].life, 13);
}
