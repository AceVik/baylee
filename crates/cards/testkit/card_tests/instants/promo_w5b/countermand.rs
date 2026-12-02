//! `Countermand` — `{2}{U}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn countermand() -> CardIndex {
    card_index("43402a6c-9fba-4a80-90b3-14bac05c574b")
}

/// Oracle: "Counter target spell. Its controller mills four cards."
#[test]
fn countermand_counters_spell_and_mills_its_controller_four() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[countermand()])
        .hand(1, &[index::GRIZZLY_BEARS])
        .battlefield(0, &[island(), island(), island(), island()])
        .battlefield(1, &[forest(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let p1_lib_before = library_size(&engine, p1);
    cast_from_hand(&mut engine, p1, index::GRIZZLY_BEARS);
    let spell = on_stack(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    partials_w1b_kit::let_the_engine_step(&mut engine);
    cast_from_hand(&mut engine, p0, countermand());
    aim_at(&mut engine, p0, spell);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_none());
    assert!(in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert_eq!(library_size(&engine, p1), p1_lib_before - 4);
    assert_eq!(partials_w1b_kit::graveyard_of(&engine, p1).len(), 5);
}
