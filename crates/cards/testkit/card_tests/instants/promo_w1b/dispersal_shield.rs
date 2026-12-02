//! `cards/instants/promo_w1b/dispersal_shield.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn dispersal_shield() -> CardIndex {
    card_index("aefb1463-76fb-419e-8cda-8c5bfb88a3d2")
}

#[test]
fn dispersal_shield_counters_spell_with_mv_at_most_greatest_controlled_mv() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[],
        &[dispersal_shield()],
        &[grizzly_bears()],
    );
    reach_their_main_phase(&mut engine, lk::P1);

    lk::float(&mut engine, lk::P1, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, lk::P1, grizzly_bears());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    let spell = on_stack(&engine, grizzly_bears()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 2)]);
    lk::cast_at(&mut engine, lk::P0, dispersal_shield(), &[spell], &[]);

    assert!(in_graveyard(&engine, lk::P1, grizzly_bears()).is_some());
    assert!(on_battlefield(&engine, lk::P1, grizzly_bears()).is_none());
}

#[test]
fn dispersal_shield_does_not_counter_spell_above_greatest_controlled_mv() {
    let mut engine = lk::game(
        SEED,
        &[llanowar_elves(), island()],
        &[index::CRAW_WURM],
        &[dispersal_shield()],
        &[grizzly_bears()],
    );
    reach_their_main_phase(&mut engine, lk::P1);

    // Opponent's Craw Wurm (MV 6) does not raise P0's greatest MV (Llanowar Elves, MV 1).
    lk::float(&mut engine, lk::P1, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, lk::P1, grizzly_bears());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    let spell = on_stack(&engine, grizzly_bears()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 2)]);
    lk::cast_at(&mut engine, lk::P0, dispersal_shield(), &[spell], &[]);
    pass_until(&mut engine, |e| at_rest(e, lk::P1));

    assert!(on_battlefield(&engine, lk::P1, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, lk::P0, dispersal_shield()).is_some());
}
