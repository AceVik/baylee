//! Behavioral test for `cards/enchantments/auras/mv_1/taste_for_mayhem.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn taste_for_mayhem() -> CardIndex {
    card_index("60e7517f-7cc5-4073-9f2c-3e6acb891128")
}

#[test]
fn taste_for_mayhem_gives_plus_two_normally_and_plus_four_when_hellbent() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), grizzly_bears()])
        .hand(0, &[taste_for_mayhem(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    cast_aura_on(&mut engine, p0, taste_for_mayhem(), bears);

    // Holding 1 card in hand -> only the base +2/+0 applies (4/2).
    assert_eq!(pt(&engine, bears), (4, 2));

    // Playing the Plains empties P0's hand -> Hellbent grants an additional +2/+0 (6/2).
    let land = in_hand(&engine, p0, plains()).unwrap();
    engine
        .apply(p0, PlayerAction::PlayLand { card: land })
        .unwrap();
    assert_eq!(hand_count(&engine, p0), 0);
    assert_eq!(pt(&engine, bears), (6, 2));

    // Drawing a card on Turn 3 turns Hellbent off again -> back to 4/2.
    next_turn_main(&mut engine, p0);
    assert_eq!(hand_count(&engine, p0), 1);
    assert_eq!(pt(&engine, bears), (4, 2));
}
