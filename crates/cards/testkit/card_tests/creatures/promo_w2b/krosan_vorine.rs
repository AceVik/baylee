//! `crates/cards/sets/2003/src/lgn/krosan_vorine.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn krosan_vorine() -> CardIndex {
    card_index("ddb95c3a-b383-4987-ba24-72e95f8e33bf")
}

/// Krosan Vorine ({3}{G} 3/2 Cat Beast, Provoke):
/// "This creature can't be blocked by more than one creature."
#[test]
fn krosan_vorine_provokes_a_defender_and_cannot_be_double_blocked() {
    let mut e = lk::game(
        SEED,
        &[krosan_vorine()],
        &[index::LLANOWAR_ELVES, index::GRIZZLY_BEARS],
        &[],
        &[],
    );
    let vorine = lk::obj(&e, lk::P0, krosan_vorine());
    let elves = lk::obj(&e, lk::P1, index::LLANOWAR_ELVES);
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    assert!(keywords(&e, vorine).contains(KeywordSet::PROVOKE));
    assert_eq!(pt(&e, vorine), (3, 2));

    // P1 taps Llanowar Elves; Vorine attacks and provokes Elves to untap and block.
    lk::pass_once(&mut e);
    tap_all_mana(&mut e, lk::P1);
    assert!(lk::tapped(&e, elves));

    let _ = lk::attackers_offered(&mut e);
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(vorine, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    lk::aim(&mut e, &[elves], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    assert!(!lk::tapped(&e, elves));

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    // Refusing to block violates Provoke; double-blocking violates MaxBlockers(1).
    assert!(
        e.apply(lk::P1, PlayerAction::DeclareBlockers { blockers: vec![] })
            .is_err(),
        "provoked creature must block"
    );
    assert!(
        e.apply(
            lk::P1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(elves, vorine), (bears, vorine)],
            },
        )
        .is_err(),
        "Krosan Vorine cannot be blocked by more than one creature"
    );

    // Single block by the provoked Elves is legal and Vorine kills it and survives.
    lk::block(&mut e, &[(elves, vorine)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, index::LLANOWAR_ELVES).is_some());
    assert!(on_battlefield(&e, lk::P0, krosan_vorine()).is_some());
    assert!(on_battlefield(&e, lk::P1, index::GRIZZLY_BEARS).is_some());
}
