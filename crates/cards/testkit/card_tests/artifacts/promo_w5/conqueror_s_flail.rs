//! `cards/artifacts/.../conqueror_s_flail.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn conqueror_s_flail() -> CardIndex {
    card_index("9aace0d3-89e6-4254-b96f-ee3a878f2f91")
}

fn woolly_thoctar() -> CardIndex {
    card_index("220bfa3b-0e17-4350-a967-cfcf05b754ef")
}

/// Gives `+1/+1` per distinct color among your permanents and stops opponents
/// from casting spells during your turn only while attached to a creature.
#[test]
fn conqueror_s_flail_scales_with_distinct_colors_and_locks_opponents_on_your_turn() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                conqueror_s_flail(),
                woolly_thoctar(),
                gray_ogre(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[mountain()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bolt = in_hand(&engine, p1, lightning_bolt()).expect("p1 Bolt in hand");
    let thoctar = on_battlefield(&engine, p0, woolly_thoctar()).expect("Thoctar on board");

    // Equip {2} onto Woolly Thoctar (R/G/W + Gray Ogre R + colorless Flail/Plains = 3 colors).
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, conqueror_s_flail(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![thoctar],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, thoctar), (8, 7));

    // Pass priority to p1 during p0's turn -> Lightning Bolt cannot be cast.
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    let offer = priority_offer(&engine);
    assert!(!offer.castable.contains(&bolt));

    // On p1's own turn, p1 IS allowed to cast Lightning Bolt.
    reach_their_main_phase(&mut engine, p1);
    assert!(priority_offer(&engine).castable.contains(&bolt));
}
