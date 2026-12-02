//! `Guardians' Pledge` — `{1}{W}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn guardians_pledge() -> CardIndex {
    card_index("32d78ffd-5bed-45e8-be6a-420149a263bb")
}

/// Oracle: "White creatures you control get +2/+2 until end of turn."
#[test]
fn guardians_pledge_pumps_only_your_white_creatures_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[guardians_pledge()])
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                index::ELITE_VANGUARD,
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::SAVANNAH_LIONS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let own_white = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let own_green = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let opp_white = on_battlefield(&engine, p1, index::SAVANNAH_LIONS).unwrap();

    cast_from_hand(&mut engine, p0, guardians_pledge());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        pt(&engine, own_white),
        (4, 3),
        "your white creature got +2/+2"
    );
    assert_eq!(
        pt(&engine, own_green),
        (2, 2),
        "your non-white creature unaffected"
    );
    assert_eq!(
        pt(&engine, opp_white),
        (2, 1),
        "opponent's white creature unaffected"
    );

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, own_white), (2, 1));
}
