//! `cards/2001/src/pls/planeswalker_s_favor.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn planeswalker_s_favor() -> CardIndex {
    card_index("1990753c-06a7-4e1f-bc0e-905a9ba6e293")
}

/// `Planeswalker's Favor` ({2}{G}, Enchantment):
/// `{3}{G}`: Target opponent reveals a card at random from their hand and
/// target creature gets +X/+X until end of turn where X is that card's MV.
#[test]
fn planeswalker_s_favor_pumps_target_creature_by_revealed_mana_value_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                planeswalker_s_favor(),
                forest(),
                forest(),
                forest(),
                forest(),
                grizzly_bears(),
            ],
        )
        .hand(1, &[earth_elemental()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, planeswalker_s_favor(), 0);
    for _ in 0..2 {
        match engine.pending().clone() {
            Pending::ChooseTargets { player_options, .. } if player_options.contains(&p1) => {
                engine
                    .apply(
                        p0,
                        PlayerAction::ChooseTargets {
                            objects: vec![],
                            players: vec![p1],
                        },
                    )
                    .unwrap();
            }
            Pending::ChooseTargets { options, .. } if options.contains(&bears) => {
                engine
                    .apply(
                        p0,
                        PlayerAction::ChooseTargets {
                            objects: vec![bears],
                            players: vec![],
                        },
                    )
                    .unwrap();
            }
            other => panic!("unexpected target prompt: {other:?}"),
        }
    }
    pass_until(&mut engine, stack_is_empty);

    // Earth Elemental has mana value 5 -> Bears gets +5/+5 (7/7) until end of turn.
    assert_eq!(pt(&engine, bears), (7, 7));
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, bears), (2, 2));
}
