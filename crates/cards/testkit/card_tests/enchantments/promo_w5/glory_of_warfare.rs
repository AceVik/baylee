//! Tests for `Glory of Warfare` (`a73757e5-3430-42ed-8d1a-922c414c7f21`).
use super::*;

fn glory_of_warfare() -> CardIndex {
    card_index("a73757e5-3430-42ed-8d1a-922c414c7f21")
}

#[test]
fn glory_of_warfare_shifts_bonus_between_turns() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(525, plains())
        .battlefield(0, &[glory_of_warfare(), grizzly_bears()])
        .battlefield(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let mine = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let theirs = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    assert_eq!(pt(&engine, mine), (4, 2));
    assert_eq!(pt(&engine, theirs), (2, 2));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, mine), (2, 4));
    assert_eq!(pt(&engine, theirs), (2, 2));
}
