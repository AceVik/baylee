//! `crates/cards/sets/2003/src/lgn/lowland_tracker.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn lowland_tracker() -> CardIndex {
    card_index("de06b33f-0793-419a-bf65-1961634af8e7")
}

/// Lowland Tracker ({4}{W} 2/2 Human Soldier, First strike, Provoke):
/// Provoke forces an opposing 2/2 to block it, and First strike kills that 2/2
/// before it deals regular combat damage back.
#[test]
fn lowland_tracker_provokes_two_two_and_wins_unharmed_with_first_strike() {
    let mut e = lk::game(
        SEED,
        &[lowland_tracker()],
        &[index::SCATHE_ZOMBIES],
        &[],
        &[],
    );
    let tracker = lk::obj(&e, lk::P0, lowland_tracker());
    let zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);
    assert!(keywords(&e, tracker).contains(KeywordSet::FIRST_STRIKE));
    assert!(keywords(&e, tracker).contains(KeywordSet::PROVOKE));
    assert_eq!(pt(&e, tracker), (2, 2));

    let _ = lk::attackers_offered(&mut e);
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(tracker, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    lk::aim(&mut e, &[zombies], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        e.apply(lk::P1, PlayerAction::DeclareBlockers { blockers: vec![] })
            .is_err(),
        "provoked Scathe Zombies must block Lowland Tracker"
    );
    lk::block(&mut e, &[(zombies, tracker)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, index::SCATHE_ZOMBIES).is_some());
    assert!(on_battlefield(&e, lk::P0, lowland_tracker()).is_some());
    assert_eq!(
        lk::damage_on(&e, tracker),
        0,
        "First strike killed Scathe Zombies before regular combat damage"
    );
}
