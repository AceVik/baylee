#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::partials_w1b_kit as kit;

fn volrath_s_dungeon() -> CardIndex {
    card_index("a8b968ea-76f3-4ee7-9d53-d251d8a9faf6")
}

#[test]
fn volrath_s_dungeon_can_be_destroyed_by_opponent_paying_five_life() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[volrath_s_dungeon()])
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, volrath_s_dungeon());
    pass_until(&mut engine, stack_is_empty);
    let dungeon = on_battlefield(&engine, p0, volrath_s_dungeon()).expect("seated");

    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    assert!(
        kit::offered(&engine, dungeon).is_empty(),
        "P1 cannot activate during P0's turn"
    );
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::ActivateAbility {
                    source: dungeon,
                    ability_index: 0
                }
            )
            .is_err()
    );
    reach_their_main_phase(&mut engine, p1);
    engine
        .apply(
            p1,
            PlayerAction::ActivateAbility {
                source: dungeon,
                ability_index: 0,
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[1].life, 15);
    assert!(on_battlefield(&engine, p0, volrath_s_dungeon()).is_none());
    assert!(in_graveyard(&engine, p0, volrath_s_dungeon()).is_some());
}
/// "Discard a card: Target player puts a card from their hand on top of their
/// library. Activate only as a sorcery." Played from rules revision 6.
#[test]
fn volrath_s_dungeon_puts_a_card_of_the_target_on_top() {
    use baylee_card_testkit::card_tests::legends_kit as lk;
    let mut e = lk::game_now(
        SEED,
        &[volrath_s_dungeon()],
        &[],
        &[sol_ring()],
        &[grizzly_bears(), gray_ogre()],
    );
    let ring = in_hand(&e, lk::P0, sol_ring()).unwrap();
    let bears = in_hand(&e, lk::P1, grizzly_bears()).unwrap();
    activate(&mut e, lk::P0, volrath_s_dungeon(), 1);
    for _ in 0..3 {
        match e.pending().clone() {
            Pending::ChoosePlayer { .. } => {
                e.apply(lk::P0, PlayerAction::ChoosePlayer(lk::P1)).unwrap();
            }
            Pending::ChooseTargets { .. } => lk::aim(&mut e, &[], &[lk::P1]),
            Pending::ChooseCards { .. } => lk::choose(&mut e, &[ring]),
            _ => break,
        }
    }
    assert_eq!(lk::zone_of(&e, ring), Zone::Graveyard, "the cost");
    let (player, options) = lk::card_choice(&mut e);
    assert_eq!(player, lk::P1, "the target chooses");
    assert!(options.contains(&bears));
    lk::choose(&mut e, &[bears]);
    lk::settle(&mut e);
    assert_eq!(lk::top_of(&e, lk::P1, 1), [bears]);
}
