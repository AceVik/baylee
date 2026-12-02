//! `Decree of Annihilation` (`SCG`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn decree_of_annihilation() -> CardIndex {
    card_index("6679b462-3c90-418c-8727-acd1a61d988b")
}

/// Hardcasting `Decree of Annihilation` exiles all artifacts, creatures, and
/// lands from the battlefield, all cards from all hands, and all cards from all
/// graveyards while leaving enchantments untouched. Cycling it destroys all
/// lands via `Trigger::CycledThis` before the cycling draw resolves.
#[test]
fn decree_of_annihilation_hardcast_exiles_zones_and_cycling_destroys_lands() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Hardcast {8}{R}{R}.
    let mut cast_game = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                sol_ring(),
                fastbond(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[forest(), index::HILL_GIANT])
        .hand(0, &[decree_of_annihilation(), plains()])
        .hand(1, &[island()])
        .start();
    keep_mulligans(&mut cast_game);
    reach_main_phase(&mut cast_game, p0);

    seed_graveyard(&mut cast_game, p0, 2);
    seed_graveyard(&mut cast_game, p1, 2);
    let ench = on_battlefield(&cast_game, p0, fastbond()).unwrap();
    let ring = on_battlefield(&cast_game, p0, sol_ring()).unwrap();
    let bear = on_battlefield(&cast_game, p0, index::GRIZZLY_BEARS).unwrap();
    let opp_land = on_battlefield(&cast_game, p1, forest()).unwrap();
    let opp_giant = on_battlefield(&cast_game, p1, index::HILL_GIANT).unwrap();
    let p0_hand_card = in_hand(&cast_game, p0, plains()).unwrap();
    let p1_hand_card = in_hand(&cast_game, p1, island()).unwrap();

    cast_from_hand(&mut cast_game, p0, decree_of_annihilation());
    pass_until(&mut cast_game, |e| at_rest(e, p0));

    assert_eq!(
        cast_game.state().object(ench).unwrap().zone,
        Zone::Battlefield,
        "enchantments are spared"
    );
    for id in [ring, bear, opp_land, opp_giant, p0_hand_card, p1_hand_card] {
        assert_eq!(cast_game.state().object(id).unwrap().zone, Zone::Exile);
    }
    assert!(lands_of(&cast_game, p0).is_empty());
    assert!(lands_of(&cast_game, p1).is_empty());
    assert!(
        cast_game
            .state()
            .zones
            .list(ZoneLocation::Hand(p0))
            .is_empty()
    );
    assert!(
        cast_game
            .state()
            .zones
            .list(ZoneLocation::Hand(p1))
            .is_empty()
    );
    assert!(
        cast_game
            .state()
            .zones
            .list(ZoneLocation::Graveyard(p1))
            .is_empty()
    );
    assert_eq!(
        cast_game
            .state()
            .zones
            .list(ZoneLocation::Graveyard(p0))
            .len(),
        1,
        "only Decree of Annihilation itself enters P0's graveyard after resolving"
    );

    // Cycling {5}{R}{R} triggers Armageddon before the cycling draw.
    let mut cyc = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[forest(), index::HILL_GIANT])
        .hand(0, &[decree_of_annihilation()])
        .start();
    keep_mulligans(&mut cyc);
    reach_main_phase(&mut cyc, p0);

    let decree = in_hand(&cyc, p0, decree_of_annihilation()).unwrap();
    let p0_bear = on_battlefield(&cyc, p0, index::GRIZZLY_BEARS).unwrap();
    let p1_giant = on_battlefield(&cyc, p1, index::HILL_GIANT).unwrap();

    tap_all_mana(&mut cyc, p0);
    cyc.apply(
        p0,
        PlayerAction::ActivateAbility {
            source: decree,
            ability_index: 0,
        },
    )
    .unwrap();
    assert_eq!(
        cyc.state().zones.list(ZoneLocation::Stack).len(),
        2,
        "CycledThis trigger stacks above cycling draw"
    );
    pass_until(&mut cyc, |e| {
        e.state().zones.list(ZoneLocation::Stack).len() == 1
    });
    assert!(
        lands_of(&cyc, p0).is_empty(),
        "all P0 lands destroyed first"
    );
    assert!(
        lands_of(&cyc, p1).is_empty(),
        "all P1 lands destroyed first"
    );
    assert!(
        cyc.state().zones.list(ZoneLocation::Hand(p0)).is_empty(),
        "cycling draw has not resolved yet"
    );

    pass_until(&mut cyc, |e| at_rest(e, p0));
    assert_eq!(cyc.state().zones.list(ZoneLocation::Hand(p0)).len(), 1);
    assert_eq!(cyc.state().object(p0_bear).unwrap().zone, Zone::Battlefield);
    assert_eq!(
        cyc.state().object(p1_giant).unwrap().zone,
        Zone::Battlefield
    );
}
