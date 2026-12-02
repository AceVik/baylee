//! Ghost-Lit Redeemer — {W} — Creature — Spirit (1/1)
//! "{W}, {T}: You gain 2 life.
//!  Channel — {1}{W}, Discard this card: You gain 4 life."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ghost_lit_redeemer() -> CardIndex {
    card_index("b6c22cbe-61e0-4d66-a78d-7016e84c303d")
}

#[test]
fn ghost_lit_redeemer_gains_2_on_battlefield_and_4_via_channel() {
    let mut e = lk::game(
        20,
        &[ghost_lit_redeemer()],
        &[],
        &[ghost_lit_redeemer()],
        &[],
    );
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 2), (ManaColor::Colorless, 1)],
    );
    lk::use_ability(&mut e, lk::P0, ghost_lit_redeemer(), 0, &[], &[]);
    assert_eq!(lk::life(&e, lk::P0), 22);

    lk::use_ability(&mut e, lk::P0, ghost_lit_redeemer(), 1, &[], &[]);
    assert_eq!(lk::life(&e, lk::P0), 26);
    assert!(in_graveyard(&e, lk::P0, ghost_lit_redeemer()).is_some());
}
