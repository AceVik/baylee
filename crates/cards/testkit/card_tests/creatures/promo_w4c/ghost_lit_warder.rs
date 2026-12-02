//! Ghost-Lit Warder — {1}{U} — Creature — Spirit (1/1)
//! "{3}{U}, {T}: Counter target spell unless its controller pays {2}.
//!  Channel — {3}{U}, Discard this card: Counter target spell unless its controller pays {4}."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ghost_lit_warder() -> CardIndex {
    card_index("cf1a4b18-62fa-46f3-baeb-c0f699c9cdde")
}

#[test]
fn ghost_lit_warder_tax_counters_or_lets_pay_both_on_bf_and_channel() {
    let mut e = lk::game(
        22,
        &[ghost_lit_warder()],
        &[],
        &[ghost_lit_warder()],
        &[lightning_bolt(), lightning_bolt()],
    );
    lk::pass_once(&mut e);
    lk::float(
        &mut e,
        lk::P1,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P1, lightning_bolt());
    lk::aim(&mut e, &[], &[lk::P0]);
    let spell1 = e.state().zones.list(ZoneLocation::Stack)[0];

    if matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P1) {
        lk::pass_once(&mut e);
    }
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 3)],
    );
    activate(&mut e, lk::P0, ghost_lit_warder(), 0);
    lk::aim(&mut e, &[spell1], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, lk::P0), 17);
    assert!(in_graveyard(&e, lk::P1, lightning_bolt()).is_some());

    if matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0) {
        lk::pass_once(&mut e);
    }
    lk::float(
        &mut e,
        lk::P1,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P1, lightning_bolt());
    lk::aim(&mut e, &[], &[lk::P0]);
    let spell2 = *e.state().zones.list(ZoneLocation::Stack).last().unwrap();

    if matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P1) {
        lk::pass_once(&mut e);
    }
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 3)],
    );
    activate(&mut e, lk::P0, ghost_lit_warder(), 1);
    lk::aim(&mut e, &[spell2], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, ghost_lit_warder()).is_some());
    assert_eq!(lk::life(&e, lk::P0), 17);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P1)).len(),
        2
    );
}
