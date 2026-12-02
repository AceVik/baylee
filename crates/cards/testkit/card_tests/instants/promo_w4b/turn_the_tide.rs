//! `Turn the Tide` — `{1}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn turn_the_tide() -> CardIndex {
    card_index("2546db90-1f6e-43f7-a116-2fefe67d489d")
}

/// Oracle: "Creatures your opponents control get -2/-0 until end of turn."
#[test]
fn turn_the_tide_reduces_only_opponents_creatures_power_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[turn_the_tide()])
        .battlefield(
            0,
            &[
                island(),
                island(),
                index::ELITE_VANGUARD,
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::HILL_GIANT, index::ELITE_VANGUARD])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let own_van = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let own_bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let opp_giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let opp_van = on_battlefield(&engine, p1, index::ELITE_VANGUARD).unwrap();

    cast_from_hand(&mut engine, p0, turn_the_tide());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, own_van), (2, 1));
    assert_eq!(pt(&engine, own_bears), (2, 2));
    assert_eq!(pt(&engine, opp_giant), (1, 3));
    assert_eq!(pt(&engine, opp_van), (0, 1));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, opp_giant), (3, 3));
    assert_eq!(pt(&engine, opp_van), (2, 1));
}
