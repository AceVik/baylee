//! `cards/2003/src/scg/force_bubble.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn force_bubble() -> CardIndex {
    card_index("655ae8e7-372b-4d8d-b33f-4aca46831abb")
}

/// `Force Bubble` ({2}{W}{W}, Enchantment):
/// Replaces damage to you with depletion counters, clears them at each end
/// step, and sacrifices itself if 4 or more counters accumulate first.
#[test]
fn force_bubble_replaces_damage_clears_at_end_and_sacrifices_at_four() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[force_bubble()])
        .battlefield(1, &[mountain(), mountain(), grizzly_bears()])
        .hand(1, &[shock(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let bubble = on_battlefield(&engine, p0, force_bubble()).unwrap();
    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let mountains = all_on_battlefield(&engine, p1, mountain());

    // Shock (2 dmg) to P0 -> 2 depletion counters, 20 life, Bubble stays.
    tap_mana_where(&mut engine, p1, |id| id == mountains[0]);
    cast_with_floating(&mut engine, p1, shock());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 20);
    assert_eq!(counters_on(&engine, bubble, counters::DEPLETION), 2);

    // P1's end step removes all depletion counters.
    reach_their_main_phase(&mut engine, p0);
    assert_eq!(counters_on(&engine, bubble, counters::DEPLETION), 0);

    // On P1's next turn, Bears (2) + Lightning Bolt (3) reach 5 >= 4 counters -> sacrificed!
    reach_their_main_phase(&mut engine, p1);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(p0, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(life_of(&engine, p0), 20);
    assert_eq!(counters_on(&engine, bubble, counters::DEPLETION), 2);

    cast_from_hand(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 20);
    assert!(in_graveyard(&engine, p0, force_bubble()).is_some());
}
