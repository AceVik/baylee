//! `cards/sets/2008/src/ala/manaplasm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn manaplasm() -> CardIndex {
    card_index("9061e2ae-7385-494a-a511-0b6531d1fe0e")
}

#[test]
fn manaplasm_grows_by_cast_spell_mana_value_until_eot_for_you_only() {
    let mut e = lk::game(
        SEED,
        &[manaplasm()],
        &[],
        &[serra_angel(), giant_growth()],
        &[lightning_bolt()],
    );
    let plasm = lk::obj(&e, lk::P0, manaplasm());
    assert_eq!(pt(&e, plasm), (1, 1));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 5), (ManaColor::Green, 1)],
    );
    cast_with_floating(&mut e, lk::P0, serra_angel());
    lk::settle(&mut e);
    assert_eq!(pt(&e, plasm), (6, 6), "Serra Angel (MV 5) gave +5/+5");

    lk::cast_at(&mut e, lk::P0, giant_growth(), &[plasm], &[]);
    assert_eq!(pt(&e, plasm), (10, 10), "+1/+1 from MV 1 and +3/+3 pump");

    // Pump resets at end of turn; opponent spells do not trigger Manaplasm.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, plasm), (1, 1));
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P1, lightning_bolt(), &[], &[lk::P0]);
    assert_eq!(pt(&e, plasm), (1, 1));
}
