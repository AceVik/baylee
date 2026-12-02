//! Tests for `Lurking Predators` (`15fbb7b1-c62d-4f82-9f35-2c10299779f4`).
use super::*;

fn lurking_predators() -> CardIndex {
    card_index("15fbb7b1-c62d-4f82-9f35-2c10299779f4")
}

#[test]
fn lurking_predators_puts_creature_into_play_or_bottoms_noncreature() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(630, forest())
        .battlefield(0, &[lurking_predators()])
        .battlefield(1, &[mountain(), mountain()])
        .hand(0, &[grizzly_bears(), plains()])
        .hand(1, &[shock(), shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Push Plains first (second from top), then Grizzly Bears on top.
    let noncreature = hand_to_library_top(&mut engine, p0, plains());
    let _creature = hand_to_library_top(&mut engine, p0, grizzly_bears());

    reach_their_main_phase(&mut engine, p1);
    tap_all_mana(&mut engine, p1);

    // Spell #1 reveals Grizzly Bears -> puts onto battlefield under P0's control.
    cast_with_floating(&mut engine, p1, shock());
    w6_aim_player(&mut engine, p1, p0);
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());

    // Spell #2 reveals noncreature Plains -> MayDo(true) moves it to bottom of library.
    cast_with_floating(&mut engine, p1, shock());
    w6_aim_player(&mut engine, p1, p0);
    w6_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(p0)).first(),
        Some(&noncreature)
    );
}
