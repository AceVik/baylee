//! `cards/creatures/mv_7/thorn_elemental.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index::{BEAST_WITHIN, INVASION_OF_BELENON, LILIANA_OF_THE_VEIL};
use baylee_core::ids::Defender;
use baylee_engine::choice::YesNoPrompt;

fn thorn_elemental() -> CardIndex {
    card_index("9cdf840d-314e-46ef-9c04-74f145d9e65b")
}

#[test]
fn thorn_elemental_casts_for_seven_and_fights_as_a_seven_seven() {
    // Unblocked: casts off {5}{G}{G} (with 6 lands insufficient) and deals 7
    // combat damage to the defending player.
    let mut engine = table7(&lots(forest(), 7), &[thorn_elemental()], &[]);
    let elemental = cast_and_resolve(&mut engine, thorn_elemental());
    assert_eq!(pt(&engine, elemental), (7, 7));

    // Next turn cycle: attack unblocked for 7 damage.
    let p0 = PlayerId::new(0);
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0 && e.state().turn.step == Step::Upkeep
    });
    reach_main_phase(&mut engine, p0);
    fight(&mut engine, &[elemental], &[]);
    assert_eq!(engine.state().players[1].life, 13);
}

#[test]
fn thorn_elemental_can_assign_no_damage_when_its_defender_leaves_combat() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    for battle in [false, true] {
        for as_unblocked in [false, true] {
            let mut duel = Duel::new(SEED, forest())
                .battlefield(0, &[thorn_elemental(), plains(), plains(), plains()])
                .hand(1, &[BEAST_WITHIN]);
            let mut defending_board = vec![grizzly_bears(), forest(), forest(), forest()];
            if battle {
                duel = duel.hand(0, &[INVASION_OF_BELENON]);
            } else {
                defending_board.push(LILIANA_OF_THE_VEIL);
            }
            let mut engine = duel.battlefield(1, &defending_board).start();
            keep_mulligans(&mut engine);
            reach_main_phase(&mut engine, p0);
            let (defender, attacked) = if battle {
                cast_from_hand(&mut engine, p0, INVASION_OF_BELENON);
                pass_until(&mut engine, |e| at_rest(e, p0));
                let siege = on_battlefield(&engine, p0, INVASION_OF_BELENON).unwrap();
                (Defender::Battle(siege), siege)
            } else {
                let walker = on_battlefield(&engine, p1, LILIANA_OF_THE_VEIL).unwrap();
                (Defender::Planeswalker(walker), walker)
            };
            let attacker = on_battlefield(&engine, p0, thorn_elemental()).unwrap();
            let blocker = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
            pass_until(&mut engine, |e| {
                matches!(e.pending(), Pending::ChooseAttackers { .. })
            });
            engine
                .apply(
                    p0,
                    PlayerAction::DeclareAttackers {
                        attackers: vec![(attacker, defender)],
                    },
                )
                .unwrap();
            pass_until(&mut engine, |e| {
                matches!(e.pending(), Pending::ChooseBlockers { .. })
            });
            engine
                .apply(
                    p1,
                    PlayerAction::DeclareBlockers {
                        blockers: vec![(blocker, attacker)],
                    },
                )
                .unwrap();

            pass_until(&mut engine, |e| at_rest(e, p1));
            cast_from_hand(&mut engine, p1, BEAST_WITHIN);
            aim_at(&mut engine, p1, attacked);
            pass_until(&mut engine, stack_is_empty);
            assert_eq!(
                engine.state().object(attacked).unwrap().zone,
                Zone::Graveyard
            );

            pass_until(&mut engine, |e| {
                matches!(e.pending(), Pending::YesNo { .. })
            });
            assert!(matches!(
                engine.pending(),
                Pending::YesNo { player, prompt: YesNoPrompt::AssignDamageAsThoughUnblocked { attacker: offered }, .. }
                    if *player == p0 && *offered == attacker
            ));
            engine.apply(p0, PlayerAction::YesNo(as_unblocked)).unwrap();
            pass_until(&mut engine, |e| e.state().turn.step == Step::CombatEnd);
            assert_eq!(engine.state().players[1].life, 20);
            assert_eq!(engine.state().object(attacker).unwrap().damage, 2);
            assert_eq!(
                on_battlefield(&engine, p1, grizzly_bears()).is_some(),
                as_unblocked
            );
            if as_unblocked {
                assert_eq!(engine.state().object(blocker).unwrap().damage, 0);
            }
        }
    }
}
