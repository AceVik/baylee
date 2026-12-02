//! `Jeskai Charm` — `{U}{R}{W}` modal instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn jeskai_charm() -> CardIndex {
    card_index("2a9a05b4-1910-4f97-a0fe-0f57017f6df0")
}

/// Oracle: "Choose one —
/// • Put target creature on top of its owner's library.
/// • Jeskai Charm deals 4 damage to target opponent or planeswalker.
/// • Creatures you control get +1/+1 and gain lifelink until end of turn."
#[test]
fn jeskai_charm_mode_zero_puts_creature_on_top_of_owners_library() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[jeskai_charm()])
        .battlefield(0, &[island(), mountain(), plains()])
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let lib_before = library_size(&engine, p1);

    cast_from_hand(&mut engine, p0, jeskai_charm());
    let mode0 = choose_cast_kind(&engine, CastModeKind::Mode(0));
    engine.apply(p0, PlayerAction::ChooseMode(mode0)).unwrap();
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_none());
    assert_eq!(library_size(&engine, p1), lib_before + 1);
    assert_eq!(
        partials_w1b_kit::library_of(&engine, p1).last().copied(),
        Some(bears)
    );
}

#[test]
fn jeskai_charm_mode_one_damages_opponent_or_planeswalker() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[jeskai_charm()])
        .battlefield(0, &[island(), mountain(), plains()])
        .battlefield(1, &[index::JACE_BELEREN])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let jace = on_battlefield(&engine, p1, index::JACE_BELEREN).unwrap();
    partials_w1b_kit::set_loyalty(&mut engine, p1, jace, 5);

    cast_from_hand(&mut engine, p0, jeskai_charm());
    let mode1 = choose_cast_kind(&engine, CastModeKind::Mode(1));
    engine.apply(p0, PlayerAction::ChooseMode(mode1)).unwrap();
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!(options, vec![jace]);
    assert_eq!(player_options, vec![p1]);
    aim_at(&mut engine, p0, jace);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::loyalty(&engine, jace), 1);
}

#[test]
fn jeskai_charm_mode_two_pumps_and_grants_lifelink_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[jeskai_charm()])
        .battlefield(
            0,
            &[
                island(),
                mountain(),
                plains(),
                index::GRIZZLY_BEARS,
                index::ELITE_VANGUARD,
            ],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let opp_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    cast_from_hand(&mut engine, p0, jeskai_charm());
    let mode2 = choose_cast_kind(&engine, CastModeKind::Mode(2));
    engine.apply(p0, PlayerAction::ChooseMode(mode2)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, bears), (3, 3));
    assert!(keywords(&engine, bears).contains(KeywordSet::LIFELINK));
    assert_eq!(pt(&engine, vanguard), (3, 2));
    assert_eq!(pt(&engine, opp_bears), (2, 2));

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert!(!keywords(&engine, bears).contains(KeywordSet::LIFELINK));
}
