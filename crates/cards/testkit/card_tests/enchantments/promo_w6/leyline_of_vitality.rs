//! Tests for `Leyline of Vitality` (`cbf2b19e-32a3-489f-9979-ba2748c52845`).
use super::*;

fn leyline_of_vitality() -> CardIndex {
    card_index("cbf2b19e-32a3-489f-9979-ba2748c52845")
}

#[test]
fn leyline_of_vitality_boosts_toughness_and_gains_life_on_creature_entry() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(627, forest())
        .battlefield(0, &[forest(), forest(), llanowar_elves()])
        .hand(0, &[leyline_of_vitality(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    w6_answer_may(&mut engine, p0, true);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    assert!(on_battlefield(&engine, p0, leyline_of_vitality()).is_some());
    assert_eq!(pt(&engine, elves), (1, 2));

    cast_from_hand(&mut engine, p0, grizzly_bears());
    w6_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    assert_eq!(pt(&engine, bears), (2, 3));
    assert_eq!(life_of(&engine, p0), 21);
}
