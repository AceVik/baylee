//! `Life // Death` (`APC`), played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn life_death() -> CardIndex {
    card_index("d476f4b3-db63-4756-ab76-4b35f63c2825")
}

/// Casting `Life` (`{G}`) animates all lands you control into 1/1 creatures
/// (still lands) until end of turn without affecting opponent's lands. Casting
/// `Death` (`{1}{B}`) returns target creature card from your graveyard to the
/// battlefield and causes you to lose life equal to its mana value.
#[test]
fn life_animates_your_lands_until_eot_and_death_reanimates_for_mv_life() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Half 1: Life ({G}).
    let mut life_game = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest()])
        .battlefield(1, &[plains()])
        .hand(0, &[life_death()])
        .start();
    keep_mulligans(&mut life_game);
    reach_main_phase(&mut life_game, p0);

    let p0_lands = lands_of(&life_game, p0);
    let p1_land = on_battlefield(&life_game, p1, plains()).unwrap();

    tap_mana_where(&mut life_game, p0, |id| id == p0_lands[0]);
    cast_with_floating(&mut life_game, p0, life_death());
    if matches!(life_game.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&life_game, CastModeKind::Normal);
        life_game.apply(p0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    pass_until(&mut life_game, |e| at_rest(e, p0));

    for &land in &p0_lands {
        let chars = life_game.state().object(land).unwrap().characteristics();
        assert!(chars.types.contains(TypeSet::LAND));
        assert!(chars.types.contains(TypeSet::CREATURE));
        assert_eq!(pt(&life_game, land), (1, 1));
    }
    assert!(
        !life_game
            .state()
            .object(p1_land)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::CREATURE),
        "opponent's lands are unaffected"
    );

    reach_their_main_phase(&mut life_game, p1);
    for &land in &p0_lands {
        assert!(
            !life_game
                .state()
                .object(land)
                .unwrap()
                .characteristics()
                .types
                .contains(TypeSet::CREATURE),
            "animation wears off at end of turn"
        );
    }

    // Half 2: Death ({1}{B}).
    let mut death_game = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp()])
        .hand(0, &[life_death(), fangren_hunter()])
        .start();
    keep_mulligans(&mut death_game);
    reach_main_phase(&mut death_game, p0);

    let hunter = hand_to_graveyard(&mut death_game, p0, fangren_hunter());
    tap_all_mana(&mut death_game, p0);
    cast_with_floating(&mut death_game, p0, life_death());
    if matches!(death_game.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&death_game, CastModeKind::Face(1));
        death_game
            .apply(p0, PlayerAction::ChooseMode(slot))
            .unwrap();
    }
    let Pending::ChooseTargets { options, .. } = death_game.pending().clone() else {
        panic!(
            "expected graveyard target for Death, got {:?}",
            death_game.pending()
        );
    };
    assert_eq!(options, vec![hunter]);
    death_game
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![hunter],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut death_game, |e| at_rest(e, p0));

    let returned = death_game.state().object(hunter).unwrap();
    assert_eq!(returned.zone, Zone::Battlefield);
    assert_eq!(returned.controller, p0);
    assert_eq!(
        life_of(&death_game, p0),
        15,
        "lost 5 life for MV 5 Fangren Hunter"
    );
}
