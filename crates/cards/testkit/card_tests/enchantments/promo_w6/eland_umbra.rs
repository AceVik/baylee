//! Tests for `Eland Umbra` (`836fdd4b-98f8-4615-ae81-9bf63205c37d`).
use super::*;

fn eland_umbra() -> CardIndex {
    card_index("836fdd4b-98f8-4615-ae81-9bf63205c37d")
}

#[test]
fn eland_umbra_grants_plus_zero_four_and_umbra_armor() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(615, plains())
        .battlefield(0, &[plains(), plains(), grizzly_bears()])
        .battlefield(1, &[swamp(), forest(), forest()])
        .hand(0, &[eland_umbra()])
        .hand(1, &[putrefy()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    w6_cast_aura(&mut engine, p0, eland_umbra(), bears);
    assert_eq!(pt(&engine, bears), (2, 6));

    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, putrefy());
    aim_at(&mut engine, p1, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p0, eland_umbra()).is_some());
    assert_eq!(pt(&engine, bears), (2, 2));
}
