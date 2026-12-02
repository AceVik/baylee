//! `cards/creatures/promo_w6f/nurturer_initiate.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn nurturer_initiate() -> CardIndex {
    card_index("78064301-f81e-4737-9cfe-b1e8757d0dd6")
}

/// Nurturer Initiate ({G} 1/1 Elf Shaman):
/// "Whenever a player casts a green spell, you may pay {1}. If you do, target
/// creature gets +1/+1 until end of turn."
#[test]
fn nurturer_initiate_triggers_on_any_players_green_spell_and_ignores_other_colors() {
    let mut e = lk::game(
        SEED,
        &[nurturer_initiate(), grizzly_bears()],
        &[],
        &[lightning_bolt(), llanowar_elves()],
        &[llanowar_elves()],
    );
    let init = lk::obj(&e, lk::P0, nurturer_initiate());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    assert_eq!(pt(&e, init), (1, 1));

    // Red spell does NOT trigger Nurturer Initiate.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[], &[lk::P1]);
    assert_eq!(pt(&e, bear), (2, 2));

    // Your green spell triggers it: target Grizzly Bears and pay {1} -> 3/3 until EOT.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P0, llanowar_elves());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[bear], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(pt(&e, bear), (3, 3));

    // Pump expires next turn; opponent casting a green spell also triggers, and declining {1} skips pump.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, bear), (2, 2));
    lk::float(&mut e, lk::P1, &[(ManaColor::Green, 1)]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    cast_with_floating(&mut e, lk::P1, llanowar_elves());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[bear], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 1);
    assert_eq!(pt(&e, bear), (2, 2));
}
