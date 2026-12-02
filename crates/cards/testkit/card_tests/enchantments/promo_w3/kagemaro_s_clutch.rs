//! `cards/2005/src/sok/kagemaro_s_clutch.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn kagemaro_s_clutch() -> CardIndex {
    card_index("f83f6ba0-bb23-4c62-8a16-b17f5fbc0740")
}

/// `Kagemaro's Clutch` ({3}{B}, Enchantment — Aura):
/// Enchanted creature gets `-X/-X` where X is the number of cards in the Aura
/// controller's hand, updating dynamically as cards leave or enter hand.
#[test]
fn kagemaro_s_clutch_gives_minus_hand_size_dynamically() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp(), forest(), forest()])
        .battlefield(1, &[earth_elemental()])
        .hand(
            0,
            &[kagemaro_s_clutch(), grizzly_bears(), forest(), plains()],
        )
        .hand(1, &[island(); 5])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elemental = on_battlefield(&engine, p1, earth_elemental()).unwrap();
    let swamps = all_on_battlefield(&engine, p0, swamp());
    tap_mana_where(&mut engine, p0, |id| swamps.contains(&id));
    cast_with_floating(&mut engine, p0, kagemaro_s_clutch());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elemental],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // P0 has 3 cards in hand (P1's 5 ignored) -> 4/5 Earth Elemental is 1/2.
    assert_eq!(pt(&engine, elemental), (1, 2));

    // P0 plays Forest (hand -> 2) -> Elemental becomes 2/3.
    play_land(&mut engine, p0, forest());
    assert_eq!(pt(&engine, elemental), (2, 3));

    // P0 casts Grizzly Bears (hand -> 1) -> Elemental becomes 3/4.
    let forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| forests.contains(&id));
    cast_with_floating(&mut engine, p0, grizzly_bears());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elemental), (3, 4));
}
