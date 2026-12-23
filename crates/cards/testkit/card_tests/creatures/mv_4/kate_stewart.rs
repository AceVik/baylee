//! `cards/creatures/mv_4/kate_stewart.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// A counter she puts on is a Soldier; paid for, her attack counts them all.
#[test]
fn time_counters_make_a_soldier_and_pump_the_attack() {
    let card = index::KATE_STEWART;
    let mut e = kit::game_now(SEED, &[card, index::THE_MOMENT], &[], &[], &[]);
    let id = kit::obj(&e, P0, card);
    let moment = kit::obj(&e, P0, index::THE_MOMENT);
    kit::next_main(&mut e, P0);
    let count = counters_on(&e, moment, CounterKind::Time);
    assert!(count > 0, "The Moment's upkeep counter");
    assert_eq!(tokens_of(&e, P0).len(), usize::from(count));
    kit::attackers_offered(&mut e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(id, Defender::Player(P1))],
        },
    )
    .unwrap();
    kit::float(&mut e, P0, &[(ManaColor::White, 8)]);
    kit::resolve_with(&mut e, &[]);
    let grown = 3 + i16::try_from(count).unwrap();
    assert_eq!(pt(&e, id), (grown, grown));
}
