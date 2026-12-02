//! `crates/cards/sets/2003/src/lgn/crested_craghorn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn crested_craghorn() -> CardIndex {
    card_index("597c390e-deeb-4452-aeda-7cf9312a8b01")
}

/// Crested Craghorn ({4}{R} 4/1 Goat Beast, Haste, Provoke):
/// Haste lets it attack the turn it enters; Provoke untaps a tapped opposing
/// creature and forces it to block.
#[test]
fn crested_craghorn_attacks_with_haste_and_provokes_tapped_defender() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::LLANOWAR_ELVES],
        &[crested_craghorn()],
        &[],
    );
    let elves = lk::obj(&e, lk::P1, index::LLANOWAR_ELVES);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e, lk::P0, crested_craghorn());
    lk::settle(&mut e);

    let horn = lk::obj(&e, lk::P0, crested_craghorn());
    assert!(keywords(&e, horn).contains(KeywordSet::HASTE));
    assert!(keywords(&e, horn).contains(KeywordSet::PROVOKE));
    assert_eq!(pt(&e, horn), (4, 1));

    // P1 taps Llanowar Elves before combat.
    lk::pass_once(&mut e);
    tap_all_mana(&mut e, lk::P1);
    assert!(lk::tapped(&e, elves));

    let able = lk::attackers_offered(&mut e);
    assert!(
        able.contains(&horn),
        "Haste lets Crested Craghorn attack immediately"
    );
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(horn, Defender::Player(lk::P1))],
        },
    )
    .unwrap();

    lk::aim(&mut e, &[elves], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    assert!(!lk::tapped(&e, elves), "Provoke untapped Llanowar Elves");

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        e.apply(lk::P1, PlayerAction::DeclareBlockers { blockers: vec![] })
            .is_err(),
        "provoked Elves must block Crested Craghorn"
    );
    lk::block(&mut e, &[(elves, horn)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, index::LLANOWAR_ELVES).is_some());
    assert!(in_graveyard(&e, lk::P0, crested_craghorn()).is_some());
    assert_eq!(lk::life(&e, lk::P1), 20);
}
