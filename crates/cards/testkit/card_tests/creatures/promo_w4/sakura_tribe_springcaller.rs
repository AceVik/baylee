//! `cards/creatures/promo_w4/sakura_tribe_springcaller.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn sakura_tribe_springcaller() -> CardIndex {
    card_index("675a0eff-4da0-45cd-9371-fca96c313f4c")
}

/// Sakura-Tribe Springcaller ({3}{G} 2/4 Snake Shaman):
/// "At the beginning of your upkeep, add {G}. Until end of turn, you don't lose
/// this mana as steps and phases end."
#[test]
fn sakura_tribe_springcaller_upkeep_green_mana_persists_until_end_of_turn() {
    let mut e = lk::game(
        SEED,
        &[sakura_tribe_springcaller()],
        &[],
        &[llanowar_elves()],
        &[],
    );
    let caller = lk::obj(&e, lk::P0, sakura_tribe_springcaller());
    assert_eq!(pt(&e, caller), (2, 4));

    // Upkeep {G} survived transition into first main phase.
    assert_eq!(lk::pool_of(&e, lk::P0, ManaColor::Green), 1);

    // Still present in second main phase after passing through combat.
    lk::through_combat(&mut e);
    assert_eq!(lk::pool_of(&e, lk::P0, ManaColor::Green), 1);

    // Can be spent in second main phase to cast Llanowar Elves.
    cast_with_floating(&mut e, lk::P0, llanowar_elves());
    lk::settle(&mut e);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    // Unused upkeep mana empties at end of turn.
    let mut e2 = lk::game(SEED, &[sakura_tribe_springcaller()], &[], &[], &[]);
    assert_eq!(lk::pool_of(&e2, lk::P0, ManaColor::Green), 1);
    reach_their_main_phase(&mut e2, lk::P1);
    assert_eq!(lk::pool_total(&e2, lk::P0), 0);
}
