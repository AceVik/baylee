//! `cards/2002/src/jud/telekinetic_bonds.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn telekinetic_bonds() -> CardIndex {
    card_index("708a76cc-d4ab-4dfd-98dd-815f5bc99364")
}

fn discard_one_cleanup(engine: &mut Engine<RegistryLookup>, player: PlayerId) {
    pass_until(
        engine,
        |e| matches!(e.pending(), Pending::DiscardChoice { player: p, .. } if *p == player),
    );
    let Pending::DiscardChoice { count, .. } = engine.pending().clone() else {
        unreachable!()
    };
    assert_eq!(count, 1);
    let card = engine.state().zones.list(ZoneLocation::Hand(player))[0];
    engine
        .apply(
            player,
            PlayerAction::ChooseObjects {
                objects: vec![card],
            },
        )
        .unwrap();
}

fn answer_bonds_trigger(
    engine: &mut Engine<RegistryLookup>,
    p0: PlayerId,
    target: ObjectId,
    pay: bool,
    toggle: bool,
) {
    pass_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::PayMana { .. },
                ..
            } if *player == p0
        )
    });
    engine.apply(p0, PlayerAction::YesNo(pay)).unwrap();
    if pay && engine.payment_window().is_some() {
        let islands = all_on_battlefield(engine, p0, island());
        tap_mana_where(engine, p0, |id| id == islands[0] || id == islands[1]);
        if engine.payment_window().is_some() {
            engine.apply(p0, PlayerAction::PassPriority).unwrap();
        }
    }
    if pay {
        pass_until(engine, |e| {
            matches!(
                e.pending(),
                Pending::YesNo {
                    player,
                    prompt: YesNoPrompt::MayDo,
                    ..
                } if *player == p0
            )
        });
        engine.apply(p0, PlayerAction::YesNo(toggle)).unwrap();
    }
    pass_until(engine, stack_is_empty);
}

/// `Telekinetic Bonds` ({2}{U}{U}{U}, Enchantment):
/// Whenever any player discards a card, paying {1}{U} lets you tap or untap
/// target permanent (accepting toggles tap state; declining leaves it as is).
#[test]
fn telekinetic_bonds_pays_to_tap_then_untap_target_permanent() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let hand0 = vec![forest(); 8];
    let hand1 = vec![mountain(); 7];
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                telekinetic_bonds(),
                island(),
                island(),
                island(),
                island(),
                grizzly_bears(),
            ],
        )
        .hand(0, &hand0)
        .hand(1, &hand1)
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    assert!(!is_tapped(&engine, bears));

    // P0 discards 1 -> pay {1}{U} and tap Bears.
    discard_one_cleanup(&mut engine, p0);
    answer_bonds_trigger(&mut engine, p0, bears, true, true);
    assert!(is_tapped(&engine, bears));

    // P1 draws to 8 and discards 1 -> decline PayMana -> Bears remains tapped.
    discard_one_cleanup(&mut engine, p1);
    answer_bonds_trigger(&mut engine, p0, bears, false, false);
    assert!(is_tapped(&engine, bears));

    // P0 turn 2 untaps lands and Bears; Bears attacks to become tapped, then cleanup discard untaps Bears.
    reach_their_main_phase(&mut engine, p0);
    let _ = attack_and_collect_blocks(&mut engine, bears, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert!(is_tapped(&engine, bears));
    discard_one_cleanup(&mut engine, p0);
    answer_bonds_trigger(&mut engine, p0, bears, true, true);
    assert!(!is_tapped(&engine, bears));
}
