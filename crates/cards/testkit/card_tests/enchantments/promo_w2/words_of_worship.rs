//! `cards/2002/src/ons/words_of_worship.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn words_of_worship() -> CardIndex {
    card_index("f1fad5ab-d087-4912-b1b9-42733fa34707")
}

/// `Words of Worship` ({2}{W}, Enchantment):
/// `{1}` replaces only the next draw this turn with gaining 5 life;
/// subsequent draws and later turns draw normally.
#[test]
fn words_of_worship_replaces_single_next_draw_this_turn_with_five_life() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[words_of_worship(), plains(), island(), island(), island()],
        )
        .hand(0, &[counsel_of_the_soratami()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib_before = library_size(&engine, p0);
    let my_plains = on_battlefield(&engine, p0, plains()).unwrap();
    tap_mana_where(&mut engine, p0, |id| id == my_plains);
    activate(&mut engine, p0, words_of_worship(), 0);
    pass_until(&mut engine, stack_is_empty);

    // Counsel draws 2 cards: 1st becomes +5 life (25), 2nd draws 1 card (lib - 1).
    let islands = all_on_battlefield(&engine, p0, island());
    tap_mana_where(&mut engine, p0, |id| islands.contains(&id));
    cast_with_floating(&mut engine, p0, counsel_of_the_soratami());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p0), 25);
    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 1);

    // Turn 2 draw step draws normally without gaining another 5 life.
    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);
    assert_eq!(life_of(&engine, p0), 25);
    assert_eq!(library_size(&engine, p0), lib_before - 2);
}
