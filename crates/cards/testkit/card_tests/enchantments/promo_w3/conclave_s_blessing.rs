//! `cards/2005/src/rav/conclave_s_blessing.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_engine::choice::TargetPrompt;

fn conclave_s_blessing() -> CardIndex {
    card_index("938e738f-c982-4bbf-b15f-0c3dd3a9901e")
}

/// `Conclave's Blessing` ({3}{W}, Convoke Aura):
/// Can tap creatures to convoke its cost and gives enchanted creature `+0/+2`
/// for each *other* creature you control (0 from itself, +2 per extra ally).
#[test]
fn conclave_s_blessing_convokes_and_grants_toughness_for_other_creatures() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[plains(), llanowar_elves(), grizzly_bears(), grizzly_bears()],
        )
        .hand(0, &[conclave_s_blessing()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let bears = all_on_battlefield(&engine, p0, grizzly_bears());
    let my_plains = on_battlefield(&engine, p0, plains()).unwrap();

    // Tap 1 Plains ({W}) and convoke with all 3 creatures ({3}) to pay {3}{W} (note Elves taps for convoke, not {G}).
    tap_mana_where(&mut engine, p0, |id| id == my_plains);
    cast_with_floating(&mut engine, p0, conclave_s_blessing());
    let mut chosen_target = false;
    for _ in 0..4 {
        match engine.pending().clone() {
            Pending::ChooseTargets {
                player,
                reason: TargetPrompt::Targets,
                ..
            } if player == p0 && !chosen_target => {
                chosen_target = true;
                engine
                    .apply(
                        p0,
                        PlayerAction::ChooseObjects {
                            objects: vec![bears[0]],
                        },
                    )
                    .unwrap();
            }
            Pending::ChooseTargets {
                player,
                reason: TargetPrompt::Convoke,
                ..
            } if player == p0 => {
                engine
                    .apply(
                        p0,
                        PlayerAction::ChooseTargets {
                            objects: vec![elves, bears[0], bears[1]],
                            players: vec![],
                        },
                    )
                    .unwrap();
                break;
            }
            other => panic!("unexpected prompt while casting Conclave's Blessing: {other:?}"),
        }
    }
    pass_until(&mut engine, stack_is_empty);

    // 2 other creatures (Elves + bears[1]) -> 2/2 Bears becomes 2/6.
    assert_eq!(pt(&engine, bears[0]), (2, 6));
    assert!(is_tapped(&engine, elves));

    // Destroy bears[1] -> only 1 other creature -> enchanted Bears becomes 2/4.
    kill(&mut engine, bears[1]);
    assert_eq!(pt(&engine, bears[0]), (2, 4));
}
