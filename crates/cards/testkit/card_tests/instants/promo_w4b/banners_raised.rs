//! `Banners Raised` — `{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn banners_raised() -> CardIndex {
    card_index("b60d83ea-18bf-4c64-b4ee-981d54629362")
}

/// Oracle: "Creatures you control get +1/+0 until end of turn."
#[test]
fn banners_raised_pumps_power_of_only_your_creatures_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[banners_raised()])
        .battlefield(
            0,
            &[mountain(), index::ELITE_VANGUARD, index::GRIZZLY_BEARS],
        )
        .battlefield(1, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    cast_from_hand(&mut engine, p0, banners_raised());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, vanguard), (3, 1));
    assert_eq!(pt(&engine, bears), (3, 2));
    assert_eq!(pt(&engine, giant), (3, 3), "opponent's creature unaffected");

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, vanguard), (2, 1));
    assert_eq!(pt(&engine, bears), (2, 2));
}
