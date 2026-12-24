//! `cards/1998/src/exo/limited_resources.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn limited_resources() -> CardIndex {
    card_index("5b287dcc-f853-4df1-8ddf-5b8b2adc2873")
}

fn keep_five_lands(
    engine: &mut Engine<RegistryLookup>,
    player: PlayerId,
    expected_options: usize,
    prefer: Option<ObjectId>,
) {
    pass_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player: p, .. } if *p == player),
    );
    let Pending::ChooseCards {
        min,
        max,
        options,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(prompt, ChoicePrompt::Generic);
    assert_eq!((min, max), (5, 5));
    assert_eq!(options.len(), expected_options);
    let mut keep = Vec::with_capacity(5);
    if let Some(first) = prefer {
        keep.push(first);
    }
    keep.extend(
        options
            .into_iter()
            .filter(|id| Some(*id) != prefer)
            .take(5 - keep.len()),
    );
    engine
        .apply(player, PlayerAction::ChooseObjects { objects: keep })
        .unwrap();
}

/// `Limited Resources` ({W}, Enchantment):
/// On ETB each player chooses five lands they control and sacrifices the rest;
/// while ten or more lands are on the battlefield, players cannot play lands,
/// and dropping below ten allows land plays again.
#[test]
fn limited_resources_caps_to_five_on_etb_and_locks_land_drops_at_ten() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                strip_mine(),
            ],
        )
        .battlefield(
            1,
            &[forest(), forest(), forest(), forest(), forest(), forest()],
        )
        .hand(0, &[limited_resources(), plains()])
        .hand(1, &[forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let mine_id = on_battlefield(&engine, p0, strip_mine()).unwrap();
    let p0_plains = all_on_battlefield(&engine, p0, plains());
    tap_mana_where(&mut engine, p0, |id| id == p0_plains[0]);
    cast_with_floating(&mut engine, p0, limited_resources());

    keep_five_lands(&mut engine, p0, 7, Some(mine_id));
    keep_five_lands(&mut engine, p1, 6, None);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(all_on_battlefield(&engine, p0, plains()).len(), 4);
    assert!(on_battlefield(&engine, p0, strip_mine()).is_some());
    assert_eq!(all_on_battlefield(&engine, p1, forest()).len(), 5);

    // Total lands = 10 -> P0 cannot play Plains from hand.
    let hand_plains = in_hand(&engine, p0, plains()).unwrap();
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected P0 priority")
    };
    assert!(legal.lands.is_empty());
    assert!(
        engine
            .apply(p0, PlayerAction::PlayLand { card: hand_plains })
            .is_err()
    );

    // Sacrifice Strip Mine to destroy a P1 Forest -> total drops to 8 (< 10).
    let target_forest = on_battlefield(&engine, p1, forest()).unwrap();
    activate(&mut engine, p0, strip_mine(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![target_forest],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Below 10 lands, P0 can play Plains (total 9) and P1 can play the 10th land.
    play_land(&mut engine, p0, plains());
    assert_eq!(all_on_battlefield(&engine, p0, plains()).len(), 5);
    assert!(
        !engine
            .state()
            .zones
            .list(ZoneLocation::Hand(p0))
            .contains(&hand_plains)
    );

    reach_their_main_phase(&mut engine, p1);
    play_land(&mut engine, p1, forest());
    assert_eq!(all_on_battlefield(&engine, p1, forest()).len(), 5);
}

/// Both players choose before a land is sacrificed (CR 101.4).
/// `COMPAT(rules_revision 7)`: below it player 0's went before player 1 was asked.
#[test]
fn limited_resources_sacrifices_nothing_before_both_have_chosen() {
    use baylee_card_testkit::card_tests::legends_kit as lk;
    use baylee_core::preset::RULES_REVISION;
    for (revision, waits) in [(RULES_REVISION, true), (6, false), (0, false)] {
        let hand = [limited_resources()];
        let mut e = lk::game_at(revision, SEED, &[plains(); 7], &[forest(); 6], &hand, &[]);
        lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
        cast_with_floating(&mut e, lk::P0, limited_resources());
        assert_eq!(lk::each_keeps(&mut e, [7, 6], 5), waits, "{revision}");
        assert_eq!(all_on_battlefield(&e, lk::P0, plains()).len(), 5);
        assert_eq!(all_on_battlefield(&e, lk::P1, forest()).len(), 5);
    }
}
