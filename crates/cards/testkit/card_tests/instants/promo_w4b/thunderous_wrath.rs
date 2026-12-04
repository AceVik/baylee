//! `Thunderous Wrath` — `{4}{R}{R}` instant with miracle `{R}`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn thunderous_wrath() -> CardIndex {
    card_index("78260893-c443-44c8-ab45-ce86ef347d98")
}

/// Oracle: "Thunderous Wrath deals 5 damage to any target. Miracle {R}"
#[test]
fn thunderous_wrath_miracles_for_one_red_and_deals_five_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[thunderous_wrath()])
        .battlefield(0, &[mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    partials_w1b_kit::replace_library(&mut engine, p0, &[thunderous_wrath()]);

    let mut miracle_answered = false;
    let mut spell_cast = false;
    for _ in 0..200 {
        match engine.pending().clone() {
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::RevealForMiracle { .. },
                ..
            } => {
                assert_eq!(player, p0);
                engine.apply(player, PlayerAction::YesNo(true)).unwrap();
            }
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::Miracle { .. },
                ..
            } => {
                assert_eq!(player, p0);
                miracle_answered = true;
                engine.apply(player, PlayerAction::YesNo(true)).unwrap();
            }
            Pending::ChooseTargets { .. } if miracle_answered => {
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
            Pending::Priority { player, .. } if engine.payment_window().is_some() => {
                assert_eq!(player, p0);
                tap_all_mana(&mut engine, p0);
                engine.apply(p0, PlayerAction::PassPriority).unwrap();
                spell_cast = true;
                break;
            }
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            other => panic!("unexpected pending during miracle: {other:?}"),
        }
    }

    assert!(miracle_answered && spell_cast);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 15);
    assert!(in_graveyard(&engine, p0, thunderous_wrath()).is_some());
}

#[test]
fn thunderous_wrath_hardcast_kills_four_toughness_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[thunderous_wrath()])
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[index::CRAW_WURM])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let wurm = on_battlefield(&engine, p1, index::CRAW_WURM).unwrap();
    cast_from_hand(&mut engine, p0, thunderous_wrath());
    aim_at(&mut engine, p0, wurm);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, index::CRAW_WURM).is_some());
}
