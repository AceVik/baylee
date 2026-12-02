//! `cards/creatures/promo_w6f/smolder_initiate.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn smolder_initiate() -> CardIndex {
    card_index("0300d8a1-ff4e-4e05-a097-4822f80c47e1")
}

/// Smolder Initiate ({B} 1/1 Elemental Shaman):
/// "Whenever a player casts a black spell, you may pay {1}. If you do, target
/// player loses 1 life."
#[test]
fn smolder_initiate_triggers_on_any_players_black_spell_and_ignores_other_colors() {
    let mut e = lk::game(
        SEED,
        &[smolder_initiate()],
        &[],
        &[giant_growth(), dark_ritual()],
        &[dark_ritual()],
    );
    let init = lk::obj(&e, lk::P0, smolder_initiate());
    assert_eq!(pt(&e, init), (1, 1));

    // Green spell does NOT trigger Smolder Initiate.
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut e, lk::P0, giant_growth(), &[init], &[]);
    assert_eq!(lk::life(&e, lk::P1), 20);

    // Your black spell triggers it: target opponent and pay {1} -> loses 1 life.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P0, dark_ritual());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P1]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 19);

    // Opponent casting a black spell also triggers; declining {1} leaves life unchanged.
    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Black, 1)]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    cast_with_floating(&mut e, lk::P1, dark_ritual());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P1]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 1);
    assert_eq!(lk::life(&e, lk::P1), 19);
}
