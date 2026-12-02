//! `Glorious Charge` — `{1}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn glorious_charge() -> CardIndex {
    card_index("754d5009-7887-4293-b554-b3decddb33f7")
}

/// Oracle: "Creatures you control get +1/+1 until end of turn."
#[test]
fn glorious_charge_pumps_your_current_creatures_until_eot_and_not_late_arrivals_or_opponents() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[glorious_charge(), index::SAVANNAH_LIONS])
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
        .battlefield(1, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    // Tap two Plains for Glorious Charge, leaving one Plains open to cast Savannah Lions later.
    crate::card_tests::instants::float_one_mana(&mut engine, p0);
    crate::card_tests::instants::float_one_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, glorious_charge());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, vanguard), (3, 2));
    assert_eq!(pt(&engine, bears), (3, 3));
    assert_eq!(pt(&engine, giant), (3, 3), "opponent's creature unaffected");

    // Creature entering later this turn does not receive the resolved PumpFilter buff (CR 611.2c).
    cast_from_hand(&mut engine, p0, index::SAVANNAH_LIONS);
    pass_until(&mut engine, stack_is_empty);
    let lions = on_battlefield(&engine, p0, index::SAVANNAH_LIONS).unwrap();
    assert_eq!(pt(&engine, lions), (2, 1));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, vanguard), (2, 1));
    assert_eq!(pt(&engine, bears), (2, 2));
}
