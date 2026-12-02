//! `crates/cards/sets/2006/src/gpt/skarrgan_firebird.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn skarrgan_firebird() -> CardIndex {
    card_index("42a96276-fddc-435e-bd47-04f9c6001ec7")
}

/// Skarrgan Firebird ({4}{R}{R} 3/3 Phoenix):
/// "Bloodthirst 3. Flying."
/// "{R}{R}{R}: Return this card from your graveyard to your hand. Activate
/// only if an opponent was dealt damage this turn."
#[test]
fn skarrgan_firebird_recurs_after_opponent_damage_and_enters_with_bloodthirst_3() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[skarrgan_firebird(), index::LIGHTNING_BOLT],
        &[],
    );
    let firebird = in_hand(&e, lk::P0, skarrgan_firebird()).unwrap();
    bury(&mut e, &[firebird]);

    // Before damaging opponent: graveyard ability is NOT offered.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 6), (ManaColor::Colorless, 4)],
    );
    assert!(
        !lk::offered(&e, skarrgan_firebird(), lk::P0, 0),
        "requires an opponent to have been dealt damage this turn"
    );

    // Bolt P1 -> now {R}{R}{R} returns Firebird from graveyard to hand.
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[], &[lk::P1]);
    assert!(lk::offered(&e, skarrgan_firebird(), lk::P0, 0));
    lk::use_ability(&mut e, lk::P0, skarrgan_firebird(), 0, &[], &[]);
    assert_eq!(lk::zone_of(&e, firebird), Zone::Hand);

    // Cast Firebird on the same turn -> Bloodthirst 3 enters it as a 6/6 Flying.
    lk::cast_at(&mut e, lk::P0, skarrgan_firebird(), &[], &[]);
    let body = lk::obj(&e, lk::P0, skarrgan_firebird());
    assert!(keywords(&e, body).contains(KeywordSet::FLYING));
    assert_eq!(counters_on(&e, body, CounterKind::P1P1), 3);
    assert_eq!(pt(&e, body), (6, 6));
}
