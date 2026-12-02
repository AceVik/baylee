//! Tests for `Ardent Plea` (`49a8ca54-30d3-42d3-b122-334d24805e1b`).
use super::*;

fn ardent_plea() -> CardIndex {
    card_index("49a8ca54-30d3-42d3-b122-334d24805e1b")
}

#[test]
fn ardent_plea_cascades_and_grants_exalted() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(503, plains())
        .battlefield(0, &[plains(), plains(), island(), llanowar_elves()])
        .hand(0, &[ardent_plea(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears_id = hand_to_library_top(&mut engine, p0, grizzly_bears());
    cast_from_hand(&mut engine, p0, ardent_plea());

    assert_eq!(w5_cascade_offer(&mut engine), bears_id);
    w5_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, ardent_plea()).is_some());
    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());

    let elf = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    attack_with_all(&mut engine, &[elf], p1);
    assert_eq!(pt(&engine, elf), (2, 2));
}

#[test]
fn ardent_plea_cascade_can_be_declined() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(504, plains())
        .battlefield(0, &[plains(), plains(), island()])
        .hand(0, &[ardent_plea(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears_id = hand_to_library_top(&mut engine, p0, grizzly_bears());
    cast_from_hand(&mut engine, p0, ardent_plea());

    assert_eq!(w5_cascade_offer(&mut engine), bears_id);
    w5_answer_may(&mut engine, p0, false);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, ardent_plea()).is_some());
    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_none());
}
