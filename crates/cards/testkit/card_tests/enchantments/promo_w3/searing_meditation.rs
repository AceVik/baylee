//! `cards/2005/src/rav/searing_meditation.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn searing_meditation() -> CardIndex {
    card_index("a6342d2c-06e3-4443-9276-b49f4a06a4da")
}

/// `Searing Meditation` ({1}{R}{W}, Enchantment):
/// Whenever you gain life, paying `{2}` deals 2 damage to any target; declining
/// deals nothing, and opponent life gain does not trigger it.
#[test]
fn searing_meditation_triggers_on_your_lifegain_and_deals_two_when_paid() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[searing_meditation(), plains(), plains(), plains(), plains()])
        .battlefield(1, &[plains(), plains(), grizzly_bears()])
        .hand(0, &[soothing_balm(), soothing_balm()])
        .hand(1, &[soothing_balm()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let plains_ids = all_on_battlefield(&engine, p0, plains());

    // Soothing Balm targets P0 -> +5 life -> Searing Meditation aims at P1's Bears -> pays {2} -> kills Bears!
    tap_mana_where(&mut engine, p0, |id| id == plains_ids[0] || id == plains_ids[1]);
    cast_with_floating(&mut engine, p0, soothing_balm());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == p0)
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p1_bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::PayTax { mana: 2 },
                ..
            } if *player == p0
        )
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    if engine.payment_window().is_some() {
        tap_mana_where(&mut engine, p0, |id| id == plains_ids[2] || id == plains_ids[3]);
        if engine.payment_window().is_some() {
            engine.apply(p0, PlayerAction::PassPriority).unwrap();
        }
    }
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 25);
    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());

    // Untap on Turn 2, gain life again, decline {2} -> P1 takes 0 damage.
    reach_their_main_phase(&mut engine, p0);
    let plains_ids = all_on_battlefield(&engine, p0, plains());
    tap_mana_where(&mut engine, p0, |id| id == plains_ids[0] || id == plains_ids[1]);
    cast_with_floating(&mut engine, p0, soothing_balm());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == p0)
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { player, prompt: YesNoPrompt::PayTax { .. }, .. } if *player == p0)
    });
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 20);
}
