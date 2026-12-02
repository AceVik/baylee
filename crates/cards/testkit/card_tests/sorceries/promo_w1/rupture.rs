//! `crates/cards/sets/2000/src/nem/rupture.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn rupture() -> CardIndex {
    card_index("d2179a54-4b45-4b67-a31c-aa1a7bcfda2c")
}

/// Rupture ({2}{R}) sacrifices a creature on resolution and deals damage equal
/// to that creature's power to each creature without flying and each player,
/// sparing creatures with flying.
#[test]
fn rupture_sacrifices_creature_and_damages_nonflyers_and_each_player_by_its_power() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4035, forest())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                wild_elephant(),
                index::WIND_DRAKE,
            ],
        )
        .battlefield(
            1,
            &[index::GRIZZLY_BEARS, fangren_hunter(), index::SERRA_ANGEL],
        )
        .hand(0, &[rupture()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elephant = on_battlefield(&engine, p0, wild_elephant()).expect("P0 Elephant");
    let drake = on_battlefield(&engine, p0, index::WIND_DRAKE).expect("P0 Drake");
    let hunter = on_battlefield(&engine, p1, fangren_hunter()).expect("P1 Hunter");
    let angel = on_battlefield(&engine, p1, index::SERRA_ANGEL).expect("P1 Angel");

    cast_from_hand(&mut engine, p0, rupture());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        unreachable!("stopped on sacrifice ChooseCards")
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (1, 1));
    assert_eq!(options.len(), 2);
    assert!(options.contains(&elephant) && options.contains(&drake));

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elephant],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert!(in_graveyard(&engine, p0, wild_elephant()).is_some());
    assert_eq!(life_of(&engine, p0), 17, "3 damage to caster");
    assert_eq!(life_of(&engine, p1), 17, "3 damage to opponent");
    assert!(
        in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_some(),
        "2/2 non-flyer dies to 3 damage"
    );
    assert_eq!(
        engine
            .state()
            .object(hunter)
            .expect("4/4 Hunter lives")
            .damage,
        3,
        "4/4 non-flyer takes 3 damage"
    );
    assert_eq!(
        engine.state().object(drake).expect("P0 flyer lives").damage,
        0,
        "flying creature takes no damage"
    );
    assert_eq!(
        engine.state().object(angel).expect("P1 flyer lives").damage,
        0,
        "opposing flying creature takes no damage"
    );
    assert!(in_graveyard(&engine, p0, rupture()).is_some());
}

/// Casting Rupture with no creatures to sacrifice deals zero damage.
#[test]
fn rupture_with_no_creature_to_sacrifice_deals_zero_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4036, forest())
        .battlefield(0, &[mountain(); 3])
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .hand(0, &[rupture()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).expect("P1 Bears");
    cast_from_hand(&mut engine, p0, rupture());
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(life_of(&engine, p0), 20);
    assert_eq!(life_of(&engine, p1), 20);
    assert_eq!(engine.state().object(bears).expect("Bears lives").damage, 0);
}
