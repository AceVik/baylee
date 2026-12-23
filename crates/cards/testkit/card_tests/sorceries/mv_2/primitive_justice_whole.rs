//! Primitive Justice: another target for each {1}{R} and each {1}{G}, and 1
//! life for each {1}{G}.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("cf38ac6e-e370-4ca5-90cd-26a1b812c63a")
}

/// "For each additional {1}{R} you paid, destroy another target artifact. For
/// each additional {1}{G} you paid, destroy another target artifact, and you
/// gain 1 life."
#[test]
fn once_each_destroys_three_and_gains_one() {
    let board = [
        index::SOL_RING,
        index::ORNITHOPTER,
        index::MEMNITE,
        index::DARKSTEEL_PENDANT,
    ];
    let mut e = kit::game_now(SEED, &[], &board, &[card()], &[]);
    let targets: Vec<_> = board[..3].iter().map(|&c| kit::obj(&e, P1, c)).collect();
    kit::float(&mut e, P0, &[(ManaColor::Red, 4), (ManaColor::Green, 2)]);
    let before = kit::life(&e, P0);
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    assert_eq!(
        pay::number(&e).2,
        (0, 2),
        "six mana: twice {{1}}{{R}} beside the {{1}}{{R}}"
    );
    pay::say(&mut e, 1);
    assert_eq!(pay::number(&e).2, (0, 1), "and once {{1}}{{G}} is left");
    pay::say(&mut e, 1);
    let Pending::ChooseTargets { min, max, .. } = e.pending().clone() else {
        panic!("targets are chosen, got {:?}", e.pending());
    };
    assert_eq!((min, max), (3, 3), "one and another for each");
    kit::aim(&mut e, &targets, &[]);
    pay::is_cast(&e, P0, spell);
    kit::settle(&mut e);
    assert!(
        targets
            .iter()
            .all(|&id| kit::zone_of(&e, id) == Zone::Graveyard)
    );
    assert_eq!(
        kit::life(&e, P0),
        before + 1,
        "for the {{1}}{{G}} and not for the {{1}}{{R}}"
    );
}

/// A cost that needs a target there is none for is not offered (CR 601.2c),
/// and unpaid the spell destroys one artifact.
#[test]
fn it_is_paid_no_oftener_than_there_are_artifacts() {
    let board = [index::SOL_RING, index::ORNITHOPTER];
    let mut e = kit::game_now(SEED, &[], &board, &[card()], &[]);
    let ring = kit::obj(&e, P1, index::SOL_RING);
    kit::float(&mut e, P0, &[(ManaColor::Red, 8)]);
    let before = kit::life(&e, P0);
    pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    assert_eq!(
        pay::number(&e).2,
        (0, 1),
        "two artifacts are one and one more"
    );
    pay::say(&mut e, 0);
    while matches!(e.pending(), Pending::ChooseNumber { .. }) {
        pay::say(&mut e, 0);
    }
    kit::aim(&mut e, &[ring], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ring), Zone::Graveyard);
    assert!(on_battlefield(&e, P1, index::ORNITHOPTER).is_some());
    assert_eq!(kit::life(&e, P0), before);

    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 8)]);
    assert!(!kit::castable(&e, P0, card()), "no artifact, no spell");
}

/// Rules revision 5: one artifact, and nothing more to pay.
#[test]
fn before_revision_six_it_destroyed_one() {
    let mut e = kit::game_at(5, SEED, &[], &[index::SOL_RING], &[card()], &[]);
    let ring = kit::obj(&e, P1, index::SOL_RING);
    kit::float(&mut e, P0, &[(ManaColor::Red, 6)]);
    kit::cast_at(&mut e, P0, card(), &[ring], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ring), Zone::Graveyard);
    assert_eq!(
        kit::pool_total(&e, P0),
        4,
        "the rest of the mana had no use"
    );
}
