//! `Split Decision` — `{1}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn split_decision() -> CardIndex {
    card_index("5f725d51-e133-488c-9ca9-1c7b0523b5bd")
}

/// Oracle: "Will of the council — Choose target instant or sorcery spell. Starting with you, each player votes for denial or duplication. If denial gets more votes, counter the spell. If duplication gets more votes or the vote is tied, copy the spell. You may choose new targets for the copy."
#[test]
fn split_decision_duplicates_and_retargets_on_tie_and_counters_on_denial_majority() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Tie vote (1 duplication, 1 denial) -> Duplication wins and copy retargets P1.
    let mut tie = Duel::new(SEED, island())
        .hand(0, &[split_decision()])
        .hand(1, &[lightning_bolt()])
        .battlefield(0, &[island(), island()])
        .battlefield(1, &[mountain()])
        .start();
    keep_mulligans(&mut tie);
    reach_their_main_phase(&mut tie, p1);

    cast_from_hand(&mut tie, p1, lightning_bolt());
    tie.apply(
        p1,
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![p0],
        },
    )
    .unwrap();
    let bolt = on_stack(&tie, p1, lightning_bolt()).unwrap();
    partials_w1b_kit::let_the_engine_step(&mut tie);

    cast_from_hand(&mut tie, p0, split_decision());
    aim_at(&mut tie, p0, bolt);
    partials_w1b_kit::drive(&mut tie, stack_is_empty, |_, pending| match pending {
        Pending::ChooseCastMode { player, .. } => {
            // Option 0 = Denial, Option 1 = Duplication
            Some(PlayerAction::ChooseMode(usize::from(*player == p0)))
        }
        Pending::ChooseTargets { .. } => Some(PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![p1],
        }),
        _ => None,
    });
    assert_eq!(life_of(&tie, p0), 17);
    assert_eq!(life_of(&tie, p1), 17);

    // Unanimous denial vote (2 denial, 0 duplication) -> Bolt countered, both stay at 20 life.
    let mut deny = Duel::new(SEED, island())
        .hand(0, &[split_decision()])
        .hand(1, &[lightning_bolt()])
        .battlefield(0, &[island(), island()])
        .battlefield(1, &[mountain()])
        .start();
    keep_mulligans(&mut deny);
    reach_their_main_phase(&mut deny, p1);

    cast_from_hand(&mut deny, p1, lightning_bolt());
    deny.apply(
        p1,
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![p0],
        },
    )
    .unwrap();
    let bolt2 = on_stack(&deny, p1, lightning_bolt()).unwrap();
    partials_w1b_kit::let_the_engine_step(&mut deny);

    cast_from_hand(&mut deny, p0, split_decision());
    aim_at(&mut deny, p0, bolt2);
    partials_w1b_kit::drive(&mut deny, stack_is_empty, |_, pending| match pending {
        Pending::ChooseCastMode { .. } => Some(PlayerAction::ChooseMode(0)),
        _ => None,
    });
    assert!(in_graveyard(&deny, p1, lightning_bolt()).is_some());
    assert_eq!(life_of(&deny, p0), 20);
    assert_eq!(life_of(&deny, p1), 20);
}
