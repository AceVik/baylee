//! `cards/2002/src/jud/spirit_cairn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn spirit_cairn() -> CardIndex {
    card_index("ae896d87-59c7-4d8d-a137-9e471d3e174e")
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

fn answer_cairn_trigger(engine: &mut Engine<RegistryLookup>, p0: PlayerId, pay: bool) {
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
        let p0_plains = all_on_battlefield(engine, p0, plains());
        tap_mana_where(engine, p0, |id| id == p0_plains[0]);
        if engine.payment_window().is_some() {
            engine.apply(p0, PlayerAction::PassPriority).unwrap();
        }
    }
    pass_until(engine, stack_is_empty);
}

/// `Spirit Cairn` ({2}{W}, Enchantment):
/// Whenever any player discards a card, you may pay {W} to create a 1/1 white
/// Spirit token with flying (declining creates nothing).
#[test]
fn spirit_cairn_makes_flying_spirit_when_paying_white_on_any_discard() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let hand0 = vec![forest(); 8];
    let hand1 = vec![mountain(); 7];
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[spirit_cairn(), plains(), plains()])
        .hand(0, &hand0)
        .hand(1, &hand1)
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // P0 discards 1 at cleanup -> pays {W} -> creates first 1/1 flying Spirit.
    discard_one_cleanup(&mut engine, p0);
    answer_cairn_trigger(&mut engine, p0, true);
    let spirits = tokens_of(&engine, p0);
    assert_eq!(spirits.len(), 1);
    assert_eq!(pt(&engine, spirits[0]), (1, 1));
    assert!(keywords(&engine, spirits[0]).contains(KeywordSet::FLYING));

    // P1 draws to 8 and discards 1 at cleanup -> P0 declines {W} -> still 1 Spirit.
    discard_one_cleanup(&mut engine, p1);
    answer_cairn_trigger(&mut engine, p0, false);
    assert_eq!(tokens_of(&engine, p0).len(), 1);

    // P0 draws to 8 on turn 2 and discards 1 -> pays remaining {W} -> 2nd Spirit created.
    discard_one_cleanup(&mut engine, p0);
    answer_cairn_trigger(&mut engine, p0, true);
    assert_eq!(tokens_of(&engine, p0).len(), 2);
}
