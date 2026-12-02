//! Tests for `Tempered Steel` (`e220138c-5fc6-487d-9fa9-f21b2fb1f12c`).
use super::*;

fn tempered_steel() -> CardIndex {
    card_index("e220138c-5fc6-487d-9fa9-f21b2fb1f12c")
}

#[test]
fn tempered_steel_pumps_your_artifact_creatures_by_two_two() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(647, plains())
        .battlefield(
            0,
            &[
                tempered_steel(),
                ornithopter(),
                baleful_strix(),
                grizzly_bears(),
            ],
        )
        .battlefield(1, &[ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let my_thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();
    let strix = on_battlefield(&engine, p0, baleful_strix()).unwrap();
    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let opp_thopter = on_battlefield(&engine, p1, ornithopter()).unwrap();

    assert_eq!(pt(&engine, my_thopter), (2, 4));
    assert_eq!(pt(&engine, strix), (3, 3));
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(pt(&engine, opp_thopter), (0, 2));
}
