use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::ACT_OF_TREASON;

#[test]
fn ebony_charm_reads_the_graveyard_seat_after_a_control_change_and_allows_zero_targets() {
    let charm = card_index("2f3237fe-9e07-4aad-8bc8-7ef4b510dd36");
    let third_player = PlayerId::new(2);
    let mut engine = Duel::table(SEED, forest(), 3)
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[charm, charm, ACT_OF_TREASON, lightning_bolt()])
        .hand(2, &[forest()])
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: baylee_core::preset::RULES_REVISION,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, lk::P0);
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());
    let third_player_land = hand_to_graveyard(&mut engine, third_player, forest());

    let mountains = all_on_battlefield(&engine, lk::P0, mountain());
    tap_mana_where(&mut engine, lk::P0, |source| mountains.contains(&source));
    lk::cast_at(&mut engine, lk::P0, ACT_OF_TREASON, &[bears], &[]);
    assert_eq!(engine.state().object(bears).unwrap().controller, lk::P0);
    lk::cast_at(&mut engine, lk::P0, lightning_bolt(), &[bears], &[]);
    assert_eq!(in_graveyard(&engine, lk::P1, grizzly_bears()), Some(bears));
    tap_all_mana(&mut engine, lk::P0);

    for (graveyard, expected, chosen) in [
        (lk::P1, bears, &[bears][..]),
        (third_player, third_player_land, &[][..]),
    ] {
        cast_with_floating(&mut engine, lk::P0, charm);
        let mode = choose_cast_kind(&engine, CastModeKind::Mode(1));
        engine
            .apply(lk::P0, PlayerAction::ChooseMode(mode))
            .unwrap();
        if matches!(engine.pending(), Pending::ChoosePlayer { .. }) {
            engine
                .apply(lk::P0, PlayerAction::ChoosePlayer(graveyard))
                .unwrap();
        }
        let Pending::ChooseTargets {
            min: 0, options, ..
        } = engine.pending()
        else {
            panic!("expected optional targets from seat {graveyard:?}");
        };
        assert_eq!(options, &[expected]);
        lk::aim(&mut engine, chosen, &[]);
        lk::settle(&mut engine);
    }

    assert_eq!(engine.state().object(bears).unwrap().zone, Zone::Exile);
    assert_eq!(
        engine.state().object(third_player_land).unwrap().zone,
        Zone::Graveyard
    );
}
