//! `cards/2002/src/ons/words_of_wilding.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn words_of_wilding() -> CardIndex {
    card_index("888582df-4fe2-4d05-9b62-10c90aaa76f2")
}

/// `Words of Wilding` ({2}{G}, Enchantment):
/// `{1}` replaces only the next draw this turn with creating a 2/2 green Bear
/// creature token; subsequent draws and later turns draw normally.
#[test]
fn words_of_wilding_replaces_single_next_draw_this_turn_with_bear_token() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[words_of_wilding(), forest(), island(), island(), island()],
        )
        .hand(0, &[counsel_of_the_soratami()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib_before = library_size(&engine, p0);
    let my_forest = on_battlefield(&engine, p0, forest()).unwrap();
    tap_mana_where(&mut engine, p0, |id| id == my_forest);
    activate(&mut engine, p0, words_of_wilding(), 0);
    pass_until(&mut engine, stack_is_empty);

    // Counsel draws 2 cards: 1st becomes a 2/2 Bear token, 2nd draws normally (lib - 1, hand 1).
    let islands = all_on_battlefield(&engine, p0, island());
    tap_mana_where(&mut engine, p0, |id| islands.contains(&id));
    cast_with_floating(&mut engine, p0, counsel_of_the_soratami());
    pass_until(&mut engine, stack_is_empty);

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&engine, tokens[0]), (2, 2));
    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 1);

    // Turn 2 draw step draws normally with no extra Bear token.
    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);
    assert_eq!(tokens_of(&engine, p0).len(), 1);
    assert_eq!(library_size(&engine, p0), lib_before - 2);
}
