//! Behavioral test for `cards/enchantments/auras/mv_5/verdant_embrace.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn verdant_embrace() -> CardIndex {
    card_index("f0bbd988-50b7-476c-9183-dfabd4a95079")
}

#[test]
fn verdant_embrace_gives_plus_three_plus_three_and_makes_saproling_each_upkeep() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                grizzly_bears(),
            ],
        )
        .hand(0, &[verdant_embrace()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    cast_aura_on(&mut engine, p0, verdant_embrace(), bears);
    assert_eq!(pt(&engine, bears), (5, 5), "enchanted Bears gets +3/+3");
    assert!(tokens_of(&engine, p0).is_empty());

    // Opponent's upkeep triggers granted ability on P0's creature -> P0 creates 1st Saproling.
    next_turn_main(&mut engine, p1);
    let turn2_tokens = tokens_of(&engine, p0);
    assert_eq!(
        turn2_tokens.len(),
        1,
        "created a 1/1 Saproling on opponent's upkeep"
    );
    assert_eq!(pt(&engine, turn2_tokens[0]), (1, 1));
    assert!(tokens_of(&engine, p1).is_empty());

    // Your upkeep (Turn 3) triggers again -> 2nd Saproling created.
    next_turn_main(&mut engine, p0);
    assert_eq!(
        tokens_of(&engine, p0).len(),
        2,
        "created a 2nd Saproling on your upkeep"
    );
}
