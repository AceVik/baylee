//! `cards/creatures/mv_4/vanille_cheerful_l_cie.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// Two milled, one permanent card back; with Fang and {3}{B}{G} the meld.
#[test]
fn it_returns_a_permanent_card_and_melds_when_paid() {
    let card = card_index("577725ae-290f-4081-8352-3317521a096f");
    let mut e = kit::game_now(
        SEED,
        &[index::FANG_FEARLESS_L_CIE],
        &[],
        &[card, index::SOL_RING, index::LIGHTNING_BOLT],
        &[],
    );
    let bolt = kit::put_on_top(&mut e, P0, index::LIGHTNING_BOLT);
    let ring = kit::put_on_top(&mut e, P0, index::SOL_RING);
    kit::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, P0, card);
    kit::resolve_with(&mut e, &[bolt, ring]);
    assert_eq!(kit::zone_of(&e, bolt), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, ring), Zone::Hand);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == P0 && e.state().turn.phase == Phase::FirstMain
    });
    kit::float(&mut e, P0, &[(ManaColor::Black, 2), (ManaColor::Green, 3)]);
    kit::resolve_with(&mut e, &[]);
    let board = e.state().zones.list(ZoneLocation::Battlefield).clone();
    assert_eq!(board.len(), 1);
    assert_eq!(pt(&e, board[0]), (7, 6));
}
