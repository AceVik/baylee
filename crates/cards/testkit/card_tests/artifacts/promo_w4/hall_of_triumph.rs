//! `cards/artifacts/.../hall_of_triumph.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn hall_of_triumph() -> CardIndex {
    card_index("716632dd-2947-4641-a1db-50e0a2b0b4e8")
}

/// Choosing a color on entry gives `+1/+1` only to creatures you control
/// of that color, leaving off-color and opponent creatures untouched.
#[test]
fn hall_of_triumph_pumps_only_your_creatures_of_chosen_color() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[gray_ogre(), llanowar_elves(), plains(), plains(), plains()],
        )
        .battlefield(1, &[hill_giant()])
        .hand(0, &[hall_of_triumph()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, hall_of_triumph());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let my_ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let my_elves = on_battlefield(&engine, p0, llanowar_elves()).expect("Elves on board");
    let their_giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");

    assert_eq!(pt(&engine, my_ogre), (3, 3));
    assert_eq!(pt(&engine, my_elves), (1, 1));
    assert_eq!(pt(&engine, their_giant), (3, 3));
}
