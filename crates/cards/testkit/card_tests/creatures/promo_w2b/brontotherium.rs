//! `crates/cards/sets/2003/src/lgn/brontotherium.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn brontotherium() -> CardIndex {
    card_index("6e3301a5-a99b-4b17-aa40-34ccc5904977")
}

/// Brontotherium ({4}{G}{G} 5/3 Beast, Trample, Provoke):
/// attacking provokes a tapped opposing creature to untap and force it to block,
/// and Trample carries the 4 excess combat damage through to the defending player.
#[test]
fn brontotherium_provokes_tapped_blocker_and_tramples_excess_damage() {
    let mut e = lk::game(SEED, &[brontotherium()], &[index::LLANOWAR_ELVES], &[], &[]);
    let bronto = lk::obj(&e, lk::P0, brontotherium());
    let elves = lk::obj(&e, lk::P1, index::LLANOWAR_ELVES);
    assert!(keywords(&e, bronto).contains(KeywordSet::TRAMPLE));
    assert!(keywords(&e, bronto).contains(KeywordSet::PROVOKE));

    // P1 taps Llanowar Elves before combat so Provoke must untap it.
    lk::pass_once(&mut e);
    tap_all_mana(&mut e, lk::P1);
    assert!(lk::tapped(&e, elves));

    let _ = lk::attackers_offered(&mut e);
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(bronto, Defender::Player(lk::P1))],
        },
    )
    .unwrap();

    // Provoke triggers: target Llanowar Elves and accept the may-untap/block clause.
    assert!(matches!(e.pending(), Pending::ChooseTargets { .. }));
    lk::aim(&mut e, &[elves], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    assert!(
        !lk::tapped(&e, elves),
        "Provoke untapped the target creature"
    );

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        e.apply(lk::P1, PlayerAction::DeclareBlockers { blockers: vec![] })
            .is_err(),
        "provoked creature must block Brontotherium if able"
    );
    lk::block(&mut e, &[(elves, bronto)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, index::LLANOWAR_ELVES).is_some());
    assert!(on_battlefield(&e, lk::P0, brontotherium()).is_some());
    assert_eq!(
        lk::life(&e, lk::P1),
        16,
        "5/3 Trample deals 4 excess over 1/1"
    );
}
