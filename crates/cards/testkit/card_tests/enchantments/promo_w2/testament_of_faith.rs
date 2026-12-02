//! `cards/2001/src/ody/testament_of_faith.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn testament_of_faith() -> CardIndex {
    card_index("bc9587cb-1b06-44ee-9bd4-c7b6c9394d45")
}

/// `Testament of Faith` ({W}, Enchantment):
/// `{X}` animates it as an X/X Wall creature with defender in addition to
/// enchantment until end of turn (blocking attackers, unable to attack,
/// reverting at EOT, and dying to SBA if activated for X = 0).
#[test]
fn testament_of_faith_animates_with_defender_blocks_then_reverts_or_dies_at_zero() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[testament_of_faith(), plains(), plains(), plains()])
        .battlefield(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let test_id = on_battlefield(&engine, p0, testament_of_faith()).unwrap();
    assert_eq!(types(&engine, test_id), TypeSet::ENCHANTMENT);

    // Activate for X = 3: becomes 3/3 Wall creature + enchantment with defender.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, testament_of_faith(), 0);
    engine.apply(p0, PlayerAction::ChooseNumber(3)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        types(&engine, test_id),
        TypeSet::ENCHANTMENT.union(TypeSet::CREATURE)
    );
    assert_eq!(pt(&engine, test_id), (3, 3));
    assert!(keywords(&engine, test_id).contains(KeywordSet::DEFENDER));

    // Defender forbids attacking.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    assert!(
        engine
            .apply(
                p0,
                PlayerAction::DeclareAttackers {
                    attackers: vec![(test_id, Defender::Player(p1))],
                },
            )
            .is_err()
    );
    engine
        .apply(p0, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();

    // End of turn expires animation.
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(types(&engine, test_id), TypeSet::ENCHANTMENT);
    assert_eq!(power_of(&engine, test_id), None);

    // Advance across P1's combat -> P0's turn 2 activates X = 0 -> 0/0 dies immediately as SBA.
    reach_their_main_phase(&mut engine, p0);
    activate(&mut engine, p0, testament_of_faith(), 0);
    engine.apply(p0, PlayerAction::ChooseNumber(0)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, testament_of_faith()).is_some());
}
