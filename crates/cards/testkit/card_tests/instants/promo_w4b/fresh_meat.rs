//! `Fresh Meat` — `{3}{G}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn fresh_meat() -> CardIndex {
    card_index("3be6e78f-f9ec-4bf4-b70f-40ba677aaa48")
}

/// Oracle: "Create a 3/3 green Beast creature token for each creature put into
/// your graveyard from the battlefield this turn."
#[test]
fn fresh_meat_counts_only_creatures_put_into_your_graveyard_from_battlefield_this_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[fresh_meat()])
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                index::ELITE_VANGUARD,
                index::GRIZZLY_BEARS,
                sol_ring(),
            ],
        )
        .battlefield(1, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let own_van = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let own_bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let own_ring = on_battlefield(&engine, p0, sol_ring()).unwrap();
    let opp_giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    // Bury 2 of YOUR creatures, 1 non-creature artifact, and 1 OPPONENT'S creature.
    bury(&mut engine, &[own_van, own_bears, own_ring, opp_giant]);

    cast_from_hand(&mut engine, p0, fresh_meat());
    pass_until(&mut engine, stack_is_empty);

    let beasts: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.controller == p0 && o.card.is_none())
        })
        .collect();
    assert_eq!(
        beasts.len(),
        2,
        "only the 2 creatures that entered P0's graveyard from the battlefield create tokens"
    );
    for beast in beasts {
        assert_eq!(pt(&engine, beast), (3, 3));
        assert_eq!(
            partials_w1b_kit::colors_of(&engine, beast),
            ColorSet::of(Color::Green)
        );
    }
}
