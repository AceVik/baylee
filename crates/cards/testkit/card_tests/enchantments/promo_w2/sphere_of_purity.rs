//! `cards/2003/src/mrd/sphere_of_purity.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sphere_of_purity() -> CardIndex {
    card_index("790d3ee2-8b93-464c-9b16-afe62db0048c")
}

fn juggernaut() -> CardIndex {
    card_index("4ac9116f-36bc-4d71-b696-d6ee064e1d58")
}

/// `Sphere of Purity` ({3}{W}, Enchantment):
/// Prevents 1 damage from each artifact that would deal damage to you
/// (`Juggernaut` 5 -> 4, `Baleful Strix` 1 -> 0), while non-artifacts deal
/// full damage to you and artifact damage to creatures is unprevented.
#[test]
fn sphere_of_purity_prevents_one_from_each_artifact_to_you_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[sphere_of_purity()])
        .battlefield(1, &[juggernaut(), baleful_strix(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let jugg = on_battlefield(&engine, p1, juggernaut()).unwrap();
    let strix = on_battlefield(&engine, p1, baleful_strix()).unwrap();
    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (jugg, Defender::Player(p0)),
                    (strix, Defender::Player(p0)),
                    (bears, Defender::Player(p0)),
                ],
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

    // 5 -> 4 (Juggernaut) + 1 -> 0 (Baleful Strix) + 2 -> 2 (Grizzly Bears) = 6 damage (20 -> 14).
    assert_eq!(life_of(&engine, p0), 14);
}

/// Damage an artifact would deal to a creature (`Serra Angel`) is not prevented.
#[test]
fn sphere_of_purity_does_not_prevent_artifact_damage_to_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[sphere_of_purity(), serra_angel()])
        .battlefield(1, &[juggernaut()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let angel = on_battlefield(&engine, p0, serra_angel()).unwrap();
    let jugg = on_battlefield(&engine, p1, juggernaut()).unwrap();

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(jugg, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareBlockers {
                blockers: vec![(angel, jugg)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert!(in_graveyard(&engine, p0, serra_angel()).is_some());
}
