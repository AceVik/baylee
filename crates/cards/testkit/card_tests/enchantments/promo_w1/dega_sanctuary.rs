//! `cards/2001/src/apc/dega_sanctuary.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dega_sanctuary() -> CardIndex {
    card_index("75c626fb-9dfc-4a94-b59f-f0e45c7b2f56")
}

fn cult_guildmage() -> CardIndex {
    card_index("c65f8949-5e37-4929-994a-ec037814bf63")
}

/// `Dega Sanctuary` ({2}{W}, Enchantment):
/// Upkeep intervening-if: no black or red permanent you control -> no life
/// (opponent's ignored); black only -> +2 life; black and red -> +4 life.
#[test]
fn dega_sanctuary_scales_upkeep_life_gain_by_black_and_red_permanents() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[dega_sanctuary(), swamp(), mountain()])
        .battlefield(1, &[cult_guildmage()])
        .hand(0, &[festering_goblin(), cult_guildmage()])
        .start();
    keep_mulligans(&mut engine);

    // Turn 1 upkeep: no black or red permanent you control -> life stays 20.
    reach_main_phase(&mut engine, p0);
    assert_eq!(life_of(&engine, p0), 20);

    // Cast mono-black Festering Goblin -> Turn 2 upkeep gains 2 life (20 -> 22).
    let my_swamp = on_battlefield(&engine, p0, swamp()).unwrap();
    tap_mana_where(&mut engine, p0, |id| id == my_swamp);
    cast_with_floating(&mut engine, p0, festering_goblin());
    pass_until(&mut engine, stack_is_empty);

    reach_main_phase(&mut engine, p0);
    assert_eq!(life_of(&engine, p0), 22);

    // Cast black-red Cult Guildmage -> Turn 3 upkeep gains 4 life instead (22 -> 26).
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, cult_guildmage());
    pass_until(&mut engine, stack_is_empty);

    reach_main_phase(&mut engine, p0);
    assert_eq!(life_of(&engine, p0), 26);
}
