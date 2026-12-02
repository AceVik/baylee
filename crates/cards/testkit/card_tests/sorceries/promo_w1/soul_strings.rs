//! `crates/cards/sets/2000/src/pcy/soul_strings.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn soul_strings() -> CardIndex {
    card_index("fac310c7-c1e5-42f9-8140-17472be21d0d")
}

/// Soul Strings ({X}{B}) returns both target creature cards from your
/// graveyard to your hand (excluding noncreatures and opponents' graveyards)
/// when no player pays {X}.
#[test]
fn soul_strings_returns_two_target_creatures_when_nobody_pays_x() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4040, forest())
        .battlefield(0, &[swamp(); 3])
        .hand(
            0,
            &[
                soul_strings(),
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
                plains(),
            ],
        )
        .hand(1, &[wild_elephant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gy_bears = hand_to_graveyard(&mut engine, p0, index::GRIZZLY_BEARS);
    let gy_giant = hand_to_graveyard(&mut engine, p0, index::HILL_GIANT);
    let gy_plains = hand_to_graveyard(&mut engine, p0, plains());
    let p1_gy_elephant = hand_to_graveyard(&mut engine, p1, wild_elephant());

    cast_from_hand(&mut engine, p0, soul_strings());
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();

    let Pending::ChooseTargets {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (2, 2));
    assert_eq!(options.len(), 2);
    assert!(options.contains(&gy_bears) && options.contains(&gy_giant));
    assert!(!options.contains(&gy_plains), "noncreature card excluded");
    assert!(
        !options.contains(&p1_gy_elephant),
        "opponent's graveyard creature excluded"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![gy_bears, gy_giant],
                players: vec![],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    for seat in [p0, p1] {
        let Pending::YesNo {
            player,
            prompt: YesNoPrompt::PayMana { cost },
            ..
        } = engine.pending().clone()
        else {
            panic!(
                "expected PayMana prompt for {seat:?}, got {:?}",
                engine.pending()
            );
        };
        assert_eq!(player, seat);
        assert_eq!(cost, baylee_core::mana::ManaCost::parse("{2}"));
        engine.apply(seat, PlayerAction::YesNo(false)).unwrap();
    }

    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(in_hand(&engine, p0, index::GRIZZLY_BEARS), Some(gy_bears));
    assert_eq!(in_hand(&engine, p0, index::HILL_GIANT), Some(gy_giant));
    assert_eq!(in_graveyard(&engine, p0, plains()), Some(gy_plains));
    assert!(in_graveyard(&engine, p0, soul_strings()).is_some());
}

/// When an opponent pays {X}, neither target creature card is returned.
#[test]
fn soul_strings_returns_nothing_when_opponent_pays_x() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4041, forest())
        .battlefield(0, &[swamp(); 3])
        .battlefield(1, &[plains(), plains()])
        .hand(
            0,
            &[soul_strings(), index::GRIZZLY_BEARS, index::HILL_GIANT],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gy_bears = hand_to_graveyard(&mut engine, p0, index::GRIZZLY_BEARS);
    let gy_giant = hand_to_graveyard(&mut engine, p0, index::HILL_GIANT);

    cast_from_hand(&mut engine, p0, soul_strings());
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![gy_bears, gy_giant],
                players: vec![],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    let Pending::YesNo { player, .. } = engine.pending().clone() else {
        panic!("expected P1 PayMana prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, p1);
    engine.apply(p1, PlayerAction::YesNo(true)).unwrap();

    tap_all_mana(&mut engine, p1);
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(
        in_graveyard(&engine, p0, index::GRIZZLY_BEARS),
        Some(gy_bears)
    );
    assert_eq!(in_graveyard(&engine, p0, index::HILL_GIANT), Some(gy_giant));
    assert!(in_hand(&engine, p0, index::GRIZZLY_BEARS).is_none());
    assert!(in_hand(&engine, p0, index::HILL_GIANT).is_none());
    assert_eq!(engine.state().players[1].mana_pool.total(), 0);
    assert!(in_graveyard(&engine, p0, soul_strings()).is_some());
}
