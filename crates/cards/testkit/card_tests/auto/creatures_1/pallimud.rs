use super::*;
use baylee_core::generated::index::{CONTROL_MAGIC, UNSUMMON};

#[test]
fn pallimud_tracks_one_chosen_players_tapped_lands_through_control_change() {
    let (owner, chosen, other) = (PlayerId::new(0), PlayerId::new(1), PlayerId::new(2));
    let pallimud = card_index("cad0f865-62e0-47ba-84ae-8e97cb52bbd1");
    let mut engine = Duel::table(SEED, forest(), 3)
        .hand(0, &[pallimud])
        .hand(1, &[CONTROL_MAGIC, UNSUMMON])
        .battlefield(0, &[mountain(), mountain(), mountain()])
        .battlefield(
            1,
            &[forest(), island(), island(), island(), island(), island()],
        )
        .battlefield(2, &[forest(), forest()])
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: baylee_core::preset::RULES_REVISION,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, owner);

    let card = in_hand(&engine, owner, pallimud).unwrap();
    assert_eq!(pt(&engine, card), (0, 3));
    cast_from_hand(&mut engine, owner, pallimud);
    assert_eq!(pt(&engine, card), (0, 3));

    let chosen_forest = on_battlefield(&engine, chosen, forest()).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == chosen),
    );
    engine
        .apply(
            chosen,
            PlayerAction::ActivateManaAbility {
                source: chosen_forest,
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == other),
    );
    tap_all_mana(&mut engine, other);

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChoosePlayer { .. })
    });
    let Pending::ChoosePlayer { player, options } = engine.pending() else {
        unreachable!();
    };
    assert_eq!(*player, owner);
    assert_eq!(options, &[chosen, other]);
    assert!(on_battlefield(&engine, owner, pallimud).is_none());
    engine
        .apply(owner, PlayerAction::ChoosePlayer(chosen))
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, owner));

    let permanent = on_battlefield(&engine, owner, pallimud).unwrap();
    assert_eq!(pt(&engine, permanent), (1, 3));
    reach_their_main_phase(&mut engine, chosen);
    assert_eq!(pt(&engine, permanent), (0, 3));

    tap_all_mana(&mut engine, chosen);
    assert_eq!(pt(&engine, permanent), (6, 3));
    cast_with_floating(&mut engine, chosen, CONTROL_MAGIC);
    aim_at(&mut engine, chosen, permanent);
    pass_until(&mut engine, |e| at_rest(e, chosen));
    assert_eq!(on_battlefield(&engine, chosen, pallimud), Some(permanent));
    assert_eq!(pt(&engine, permanent), (6, 3));

    cast_with_floating(&mut engine, chosen, UNSUMMON);
    aim_at(&mut engine, chosen, permanent);
    pass_until(&mut engine, |e| at_rest(e, chosen));
    let card = in_hand(&engine, owner, pallimud).unwrap();
    assert_eq!(pt(&engine, card), (0, 3));
    let departed = engine
        .state()
        .last_known_characteristics(permanent)
        .unwrap();
    assert_eq!((departed.power, departed.toughness), (Some(6), Some(3)));

    reach_their_main_phase(&mut engine, owner);
    cast_from_hand(&mut engine, owner, pallimud);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == other),
    );
    assert_eq!(tap_all_mana(&mut engine, other), 2);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChoosePlayer { .. })
    });
    engine
        .apply(owner, PlayerAction::ChoosePlayer(other))
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, owner));
    let returned = on_battlefield(&engine, owner, pallimud).unwrap();
    assert_eq!(pt(&engine, returned), (2, 3));
}
