//! `Book Burning` (`JUD`), played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn book_burning() -> CardIndex {
    card_index("644a8946-4890-4c2b-978f-02eedc95b5ad")
}

/// Book Burning asks every player in APNAP order. Only if they all
/// decline does the target mill six cards.
#[test]
fn book_burning_mills_six_unless_any_player_takes_six_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Case 1: neither player takes 6 damage -> target opponent mills 6.
    let mut milled = Duel::new(SEED, mountain())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[mountain(); 2])
        .hand(0, &[book_burning()])
        .start();
    keep_mulligans(&mut milled);
    reach_main_phase(&mut milled, p0);

    let lib_before = library_size(&milled, p1);
    cast_from_hand(&mut milled, p0, book_burning());
    milled.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    pass_until(&mut milled, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    let Pending::YesNo { player, .. } = milled.pending().clone() else {
        unreachable!()
    };
    assert_eq!(player, p0, "APNAP asks active player first");
    milled.apply(p0, PlayerAction::YesNo(false)).unwrap();

    let Pending::YesNo { player, .. } = milled.pending().clone() else {
        panic!("expected P1 choice, got {:?}", milled.pending());
    };
    assert_eq!(player, p1);
    milled.apply(p1, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut milled, |e| at_rest(e, p0));

    assert_eq!(life_of(&milled, p0), 20);
    assert_eq!(life_of(&milled, p1), 20);
    assert_eq!(library_size(&milled, p1), lib_before - 6);
    assert_eq!(
        milled.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        6
    );

    // Case 2: P1 chooses to take 6 damage -> no mill.
    let mut opp_paid = Duel::new(SEED, mountain())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[mountain(); 2])
        .hand(0, &[book_burning()])
        .start();
    keep_mulligans(&mut opp_paid);
    reach_main_phase(&mut opp_paid, p0);

    let lib_before = library_size(&opp_paid, p1);
    let log_start = opp_paid.state().journal.entries().len();
    cast_from_hand(&mut opp_paid, p0, book_burning());
    opp_paid.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    pass_until(&mut opp_paid, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    opp_paid.apply(p0, PlayerAction::YesNo(false)).unwrap();
    opp_paid.apply(p1, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut opp_paid, |e| at_rest(e, p0));

    assert_eq!(life_of(&opp_paid, p0), 20);
    assert_eq!(life_of(&opp_paid, p1), 14);
    assert_eq!(library_size(&opp_paid, p1), lib_before);
    assert!(
        opp_paid
            .state()
            .zones
            .list(ZoneLocation::Graveyard(p1))
            .is_empty()
    );
    let dealt = opp_paid.state().journal.entries()[log_start..]
        .iter()
        .any(|entry| matches!(entry.event, GameEvent::DamageDealt { amount: 6, .. }));
    assert!(dealt, "Book Burning deals 6 damage rather than life loss");

    // Both players can take the damage. Neither has to mill.
    let mut self_paid = Duel::new(SEED, mountain())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[mountain(); 2])
        .hand(0, &[book_burning()])
        .start();
    keep_mulligans(&mut self_paid);
    reach_main_phase(&mut self_paid, p0);

    let lib_before = library_size(&self_paid, p1);
    cast_from_hand(&mut self_paid, p0, book_burning());
    self_paid.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    pass_until(&mut self_paid, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    self_paid.apply(p0, PlayerAction::YesNo(true)).unwrap();
    self_paid.apply(p1, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut self_paid, |e| at_rest(e, p0));

    assert_eq!(life_of(&self_paid, p0), 14);
    assert_eq!(life_of(&self_paid, p1), 14);
    assert_eq!(library_size(&self_paid, p1), lib_before);
}
