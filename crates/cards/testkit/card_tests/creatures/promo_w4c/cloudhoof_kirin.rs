//! Cloudhoof Kirin — {3}{U}{U} — Legendary Creature — Kirin Spirit (4/4)
//! "Flying; Whenever you cast a Spirit or Arcane spell, you may have target player mill X
//!  cards, where X is that spell's mana value."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn cloudhoof_kirin() -> CardIndex {
    card_index("82d8732b-8246-4fbf-96aa-e192daf527f1")
}

fn venerable_kumo() -> CardIndex {
    card_index("3910a155-89dc-45fe-98ec-762e8e42f052")
}

#[test]
fn cloudhoof_kirin_mills_target_player_equal_to_spirit_mana_value() {
    let mut e = lk::game(11, &[cloudhoof_kirin()], &[], &[venerable_kumo()], &[]);
    let kirin = lk::obj(&e, lk::P0, cloudhoof_kirin());
    let p1_lib_before = e.state().zones.list(ZoneLocation::Library(lk::P1)).len();
    assert!(keywords(&e, kirin).contains(KeywordSet::FLYING));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e, lk::P0, venerable_kumo());
    lk::aim(&mut e, &[], &[lk::P1]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(lk::P1)).len(),
        p1_lib_before - 5
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P1)).len(),
        5
    );
}
