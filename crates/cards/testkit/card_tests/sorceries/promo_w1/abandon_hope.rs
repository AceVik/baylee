//! `crates/cards/sets/1997/src/tmp/abandon_hope.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn abandon_hope() -> CardIndex {
    card_index("8adbba6e-03ef-4278-aec5-8a4496b377a8")
}

/// Abandon Hope ({X}{1}{B}): discarding X cards is an additional casting cost,
/// paid before the spell resolves, then the caster privately looks at the
/// target opponent's hand and makes them discard X chosen cards.
#[test]
fn abandon_hope_discards_x_on_cast_and_forces_opponent_to_discard_x_chosen() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4001, forest())
        .battlefield(0, &[swamp(); 4])
        .hand(0, &[abandon_hope(), plains(), forest(), mountain()])
        .hand(1, &[island(), sol_ring(), counterspell()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let pitch1 = in_hand(&engine, p0, plains()).expect("Plains in hand");
    let pitch2 = in_hand(&engine, p0, forest()).expect("Forest in hand");
    let kept_own = in_hand(&engine, p0, mountain()).expect("Mountain in hand");
    let opp_island = in_hand(&engine, p1, island()).expect("P1 Island");
    let opp_ring = in_hand(&engine, p1, sol_ring()).expect("P1 Sol Ring");
    let opp_counter = in_hand(&engine, p1, counterspell()).expect("P1 Counterspell");
    let journal_before = engine.state().journal.len();

    cast_from_hand(&mut engine, p0, abandon_hope());
    let Pending::ChooseNumber { player, max, .. } = engine.pending().clone() else {
        panic!("expected X choice, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!(max, 2, "4 mana pays {{X}}{{1}}{{B}} for at most X = 2");
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();

    let Pending::ChoosePlayer { player, options } = engine.pending().clone() else {
        panic!(
            "expected target opponent choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p0);
    assert_eq!(options, vec![p1], "only opponents may be targeted");
    engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    for pitch in [pitch1, pitch2] {
        let Pending::ChooseCards {
            player,
            options,
            min,
            max,
            prompt,
            ..
        } = engine.pending().clone()
        else {
            panic!("expected discard cost prompt, got {:?}", engine.pending());
        };
        assert_eq!(player, p0);
        assert_eq!((min, max), (1, 1));
        assert_eq!(prompt, ChoicePrompt::CostDiscard);
        assert!(options.contains(&pitch));
        engine
            .apply(
                p0,
                PlayerAction::ChooseObjects {
                    objects: vec![pitch],
                },
            )
            .unwrap();
    }

    // Additional cost is paid on cast, before the spell resolves (CR 601.2h).
    assert!(on_stack(&engine, abandon_hope()).is_some());
    assert!(in_graveyard(&engine, p0, plains()).is_some());
    assert!(in_graveyard(&engine, p0, forest()).is_some());
    assert_eq!(in_hand(&engine, p0, mountain()), Some(kept_own));
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p1)).len(),
        3,
        "opponent has not discarded yet while the spell sits on the stack"
    );

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        unreachable!("stopped on ChooseCards")
    };
    assert_eq!(player, p0, "caster chooses from opponent's hand");
    assert_eq!((min, max), (2, 2));
    assert_eq!(prompt, ChoicePrompt::LookAtHand);
    assert_eq!(options.len(), 3);
    assert!(options.contains(&opp_island));
    assert!(options.contains(&opp_ring));
    assert!(options.contains(&opp_counter));

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![opp_ring, opp_counter],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert!(in_graveyard(&engine, p1, sol_ring()).is_some());
    assert!(in_graveyard(&engine, p1, counterspell()).is_some());
    assert_eq!(in_hand(&engine, p1, island()), Some(opp_island));
    assert!(in_graveyard(&engine, p0, abandon_hope()).is_some());
    assert!(
        !engine.state().journal.entries()[journal_before..]
            .iter()
            .any(|e| matches!(e.event, GameEvent::Revealed { player, .. } if player == p1)),
        "looking at opponent's hand does not publicly reveal it"
    );
}

/// Countering Abandon Hope does not refund the X cards discarded as an
/// additional cost to cast it.
#[test]
fn abandon_hope_keeps_discarded_cost_even_when_countered() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4002, forest())
        .battlefield(0, &[swamp(); 3])
        .battlefield(1, &[island(), island()])
        .hand(0, &[abandon_hope(), plains()])
        .hand(1, &[counterspell(), sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let pitch = in_hand(&engine, p0, plains()).expect("Plains in hand");
    cast_from_hand(&mut engine, p0, abandon_hope());
    engine.apply(p0, PlayerAction::ChooseNumber(1)).unwrap();
    engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![pitch],
            },
        )
        .unwrap();

    counter_the_top_spell(&mut engine, p0, p1);
    assert!(in_graveyard(&engine, p0, plains()).is_some());
    assert!(in_graveyard(&engine, p0, abandon_hope()).is_some());
    assert!(in_hand(&engine, p1, sol_ring()).is_some());
}
