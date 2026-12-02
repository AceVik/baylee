//! `Cower in Fear` — `{1}{B}{B}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn cower_in_fear() -> CardIndex {
    card_index("f1519fe3-af13-4491-9020-4a8d8f474713")
}

/// Oracle: "Creatures your opponents control get -1/-1 until end of turn."
#[test]
fn cower_in_fear_shrinks_only_opponents_creatures_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[cower_in_fear()])
        .battlefield(0, &[swamp(), swamp(), swamp(), index::ELITE_VANGUARD])
        .battlefield(
            1,
            &[
                index::ELITE_VANGUARD,
                index::GRIZZLY_BEARS,
                index::LLANOWAR_ELVES,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let own_van = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let opp_van = on_battlefield(&engine, p1, index::ELITE_VANGUARD).unwrap();
    let opp_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let opp_elves = on_battlefield(&engine, p1, index::LLANOWAR_ELVES).unwrap();

    cast_from_hand(&mut engine, p0, cower_in_fear());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, own_van), (2, 1), "your creatures unaffected");
    assert_eq!(pt(&engine, opp_bears), (1, 1));
    assert_eq!(partials_w1b_kit::zone_of(&engine, opp_van), Zone::Graveyard);
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, opp_elves),
        Zone::Graveyard
    );

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, opp_bears), (2, 2));
}
