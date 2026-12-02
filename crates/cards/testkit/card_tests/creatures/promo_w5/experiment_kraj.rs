//! `dis/experiment_kraj.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn experiment_kraj() -> CardIndex {
    card_index("93cfa771-067f-44ed-9e29-6caf698ee9aa")
}

/// `{T}` puts a +1/+1 counter on target creature, and Kraj gains all activated
/// abilities of each other creature with a +1/+1 counter on it (including opponents').
#[test]
fn experiment_kraj_puts_counter_and_gains_other_creatures_activated_abilities() {
    let mut e = lk::game(
        SEED,
        &[experiment_kraj()],
        &[index::PRODIGAL_SORCERER],
        &[],
        &[],
    );
    let kraj = lk::obj(&e, lk::P0, experiment_kraj());
    let sorc = lk::obj(&e, lk::P1, index::PRODIGAL_SORCERER);
    assert_eq!(pt(&e, kraj), (4, 6));

    // Before the Sorcerer has a +1/+1 counter, Kraj only has its own ability 1.
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("expected priority");
    };
    let before: Vec<u32> = legal
        .abilities
        .iter()
        .filter(|&&(id, _)| id == kraj)
        .map(|&(_, ai)| ai)
        .collect();
    assert_eq!(before, vec![1]);

    lk::use_ability(&mut e, lk::P0, experiment_kraj(), 1, &[sorc], &[]);
    assert_eq!(counters_on(&e, sorc, CounterKind::P1P1), 1);

    // Advance to P0's next turn so Kraj untaps, then activate Sorcerer's granted ping.
    let turn = e.state().turn.number;
    pass_until(&mut e, |e| {
        e.state().turn.number > turn
            && e.state().turn.active == lk::P0
            && e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    });
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("expected priority");
    };
    let granted = legal
        .abilities
        .iter()
        .find(|&&(id, ai)| id == kraj && ai != 1)
        .map(|&(_, ai)| ai)
        .expect("Kraj gained Prodigal Sorcerer's activated ability");
    lk::use_ability(&mut e, lk::P0, experiment_kraj(), granted, &[], &[lk::P1]);
    assert_eq!(lk::life(&e, lk::P1), 19);
}
