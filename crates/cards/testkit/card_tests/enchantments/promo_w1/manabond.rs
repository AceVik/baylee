//! `cards/1998/src/exo/manabond.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn manabond() -> CardIndex {
    card_index("482006a0-bb2a-4533-891b-2195da5e0f01")
}

/// `Manabond` ({G}, Enchantment):
/// At end step, accepting puts all land cards from your hand onto the
/// battlefield and discards your remaining hand.
#[test]
fn manabond_accepting_puts_all_lands_onto_battlefield_and_discards_rest() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[manabond()])
        .hand(
            0,
            &[forest(), mountain(), grizzly_bears(), lightning_bolt()],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    pass_until(&mut engine, |e| {
        e.state().turn.step == Step::End
            && matches!(
                e.pending(),
                Pending::YesNo {
                    player,
                    prompt: YesNoPrompt::MayDo,
                    ..
                } if *player == p0
            )
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, forest()).is_some());
    assert!(on_battlefield(&engine, p0, mountain()).is_some());
    assert!(in_graveyard(&engine, p0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p0, lightning_bolt()).is_some());
    assert!(engine.state().zones.list(ZoneLocation::Hand(p0)).is_empty());
}

/// Declining `Manabond` at the end step leaves every card in your hand.
#[test]
fn manabond_declining_keeps_hand_intact() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[manabond()])
        .hand(0, &[forest(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    pass_until(&mut engine, |e| {
        e.state().turn.step == Step::End
            && matches!(
                e.pending(),
                Pending::YesNo {
                    player,
                    prompt: YesNoPrompt::MayDo,
                    ..
                } if *player == p0
            )
    });
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, forest()).is_none());
    assert!(in_hand(&engine, p0, forest()).is_some());
    assert!(in_hand(&engine, p0, grizzly_bears()).is_some());
}
