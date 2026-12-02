//! `Decree of Pain` (`SCG`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn decree_of_pain() -> CardIndex {
    card_index("932668fa-d6e3-41c0-ad0c-8e0a00e68d11")
}

/// Hardcasting `Decree of Pain` destroys all creatures without regeneration and
/// draws one card per creature actually destroyed (excluding indestructible
/// survivors). Cycling it gives all creatures -2/-2 until end of turn before
/// the cycling draw resolves.
#[test]
fn decree_of_pain_draws_for_destroyed_and_cycling_shrinks_board() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Hardcast {6}{B}{B}: kills Bear + regenerating Skeletons, spares Gargoyle -> draws 2.
    let mut cast_game = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[swamp(), index::DRUDGE_SKELETONS, darksteel_gargoyle()])
        .hand(0, &[decree_of_pain()])
        .start();
    keep_mulligans(&mut cast_game);
    reach_main_phase(&mut cast_game, p0);

    let bear = on_battlefield(&cast_game, p0, index::GRIZZLY_BEARS).unwrap();
    let skel = on_battlefield(&cast_game, p1, index::DRUDGE_SKELETONS).unwrap();
    let gargoyle = on_battlefield(&cast_game, p1, darksteel_gargoyle()).unwrap();
    let lib_before = library_size(&cast_game, p0);

    cast_from_hand(&mut cast_game, p0, decree_of_pain());
    cast_game.apply(p0, PlayerAction::PassPriority).unwrap();
    tap_all_mana(&mut cast_game, p1);
    cast_game
        .apply(
            p1,
            PlayerAction::ActivateAbility {
                source: skel,
                ability_index: 0,
            },
        )
        .unwrap();
    pass_until(&mut cast_game, |e| at_rest(e, p0));

    assert_eq!(
        cast_game.state().object(bear).unwrap().zone,
        Zone::Graveyard
    );
    assert_eq!(
        cast_game.state().object(skel).unwrap().zone,
        Zone::Graveyard,
        "cannot be regenerated"
    );
    assert_eq!(
        cast_game.state().object(gargoyle).unwrap().zone,
        Zone::Battlefield,
        "indestructible creature is not destroyed"
    );
    assert_eq!(
        library_size(&cast_game, p0),
        lib_before - 2,
        "draws 2 cards (only actually destroyed creatures count)"
    );

    // Cycling {3}{B}{B}: -2/-2 kills 2/2 Bear, shrinks 3/3 Hill Giant to 1/1 until EOT.
    let mut cyc = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(); 5])
        .battlefield(1, &[index::GRIZZLY_BEARS, index::HILL_GIANT])
        .hand(0, &[decree_of_pain()])
        .start();
    keep_mulligans(&mut cyc);
    reach_main_phase(&mut cyc, p0);

    let decree = in_hand(&cyc, p0, decree_of_pain()).unwrap();
    let opp_bear = on_battlefield(&cyc, p1, index::GRIZZLY_BEARS).unwrap();
    let opp_giant = on_battlefield(&cyc, p1, index::HILL_GIANT).unwrap();

    tap_all_mana(&mut cyc, p0);
    cyc.apply(
        p0,
        PlayerAction::ActivateAbility {
            source: decree,
            ability_index: 0,
        },
    )
    .unwrap();
    pass_until(&mut cyc, |e| {
        e.state().zones.list(ZoneLocation::Stack).len() == 1
    });

    assert_eq!(cyc.state().object(opp_bear).unwrap().zone, Zone::Graveyard);
    assert_eq!(pt(&cyc, opp_giant), (1, 1));
    assert!(
        cyc.state().zones.list(ZoneLocation::Hand(p0)).is_empty(),
        "shrink happens before cycling draw"
    );

    pass_until(&mut cyc, |e| at_rest(e, p0));
    assert_eq!(cyc.state().zones.list(ZoneLocation::Hand(p0)).len(), 1);

    reach_their_main_phase(&mut cyc, p1);
    assert_eq!(pt(&cyc, opp_giant), (3, 3), "-2/-2 wears off at cleanup");
}
