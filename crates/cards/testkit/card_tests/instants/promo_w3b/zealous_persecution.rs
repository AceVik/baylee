//! `Zealous Persecution` — `{W}{B}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn zealous_persecution() -> CardIndex {
    card_index("ccf8d919-1399-4bef-94ac-04c67f122828")
}

/// Oracle: "Until end of turn, creatures you control get +1/+1 and creatures your
/// opponents control get -1/-1."
#[test]
fn zealous_persecution_buffs_yours_and_debuffs_opponents_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[zealous_persecution()])
        .battlefield(0, &[plains(), swamp(), index::GRIZZLY_BEARS])
        .battlefield(
            1,
            &[
                index::SAVANNAH_LIONS,
                index::HILL_GIANT,
                index::ELITE_VANGUARD,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let lions = on_battlefield(&engine, p1, index::SAVANNAH_LIONS).unwrap();
    let vanguard = on_battlefield(&engine, p1, index::ELITE_VANGUARD).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    cast_from_hand(&mut engine, p0, zealous_persecution());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, bears), (3, 3), "your 2/2 becomes 3/3");
    assert_eq!(pt(&engine, giant), (2, 2), "opponent's 3/3 becomes 2/2");
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, lions),
        Zone::Graveyard,
        "opponent's 2/1 dies to -1/-1"
    );
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, vanguard),
        Zone::Graveyard,
        "opponent's 2/1 dies to -1/-1"
    );

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(pt(&engine, giant), (3, 3));
}
