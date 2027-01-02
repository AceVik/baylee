//! `cards/lands/planar_nexus.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

#[test]
fn planar_nexus_filters_mana_into_any_chosen_color() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[planar_nexus(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana_but(&mut engine, p0, Some(planar_nexus()));
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        1
    );

    activate(&mut engine, p0, planar_nexus(), 1);

    let Pending::ChooseColor { player, options } = engine.pending().clone() else {
        panic!("expected ChooseColor, got {:?}", engine.pending())
    };
    assert_eq!(player, p0);
    assert!(options.contains(&ManaColor::Blue));

    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Blue))
        .unwrap();

    let pool = &engine.state().players[0].mana_pool;
    assert_eq!(pool.available(ManaColor::Blue), 1);
    assert_eq!(pool.available(ManaColor::Green), 0);
    assert_eq!(pool.total(), 1);

    let nexus = on_battlefield(&engine, p0, planar_nexus()).expect("nexus on battlefield");
    assert!(is_tapped(&engine, nexus));
}

#[test]
fn planar_nexus_has_every_nonbasic_land_type_in_every_zone_and_completes_tron() {
    use baylee_core::{
        generated::{index, subtypes},
        types::SubtypeSet,
    };
    let p0 = PlayerId::new(0);
    let mut e = Duel::new(SEED, forest())
        .battlefield(0, &[index::PLANAR_NEXUS, index::URZA_S_TOWER])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, p0);
    let nexus = on_battlefield(&e, p0, index::PLANAR_NEXUS).unwrap();
    let expected = baylee_engine::every_type::land(e.state().rules_revision)
        .difference(SubtypeSet::BASIC_LANDS);
    assert_eq!(
        e.state().object(nexus).unwrap().characteristics().subtypes,
        expected
    );
    activate(&mut e, p0, index::URZA_S_TOWER, 0);
    assert_eq!(
        e.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        3
    );
    for zone in [
        ZoneLocation::Hand(p0),
        ZoneLocation::Library(p0),
        ZoneLocation::Graveyard(p0),
        ZoneLocation::Exile(p0),
    ] {
        e.dev_state_mut(p0)
            .unwrap()
            .move_object(
                nexus,
                zone,
                baylee_engine::zone::ZonePosition::Top,
                baylee_engine::event::Cause::Effect,
            )
            .unwrap();
        assert_eq!(
            e.state().object(nexus).unwrap().characteristics().subtypes,
            expected
        );
    }
}

#[test]
fn planar_nexus_loses_its_land_types_under_evil_presence_and_regains_them_when_it_leaves() {
    use baylee_core::{
        generated::{index, subtypes},
        types::SubtypeSet,
    };
    let p0 = PlayerId::new(0);
    let mut e = Duel::new(SEED, forest())
        .battlefield(0, &[index::PLANAR_NEXUS])
        .hand(0, &[index::EVIL_PRESENCE])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, p0);
    let nexus = on_battlefield(&e, p0, index::PLANAR_NEXUS).unwrap();
    e.dev_state_mut(p0).unwrap().players[0]
        .mana_pool
        .add(ManaColor::Black, 1);
    e.refresh_offer();
    cast_from_hand(&mut e, p0, index::EVIL_PRESENCE);
    aim_at(&mut e, p0, nexus);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state().object(nexus).unwrap().characteristics().subtypes,
        SubtypeSet::from_slice(&[subtypes::land::SWAMP])
    );
    let moon = on_battlefield(&e, p0, index::EVIL_PRESENCE).unwrap();
    bury(&mut e, &[moon]);
    e.apply(p0, PlayerAction::PassPriority).unwrap();
    assert_eq!(
        e.state().object(nexus).unwrap().characteristics().subtypes,
        baylee_engine::every_type::land(e.state().rules_revision)
            .difference(SubtypeSet::BASIC_LANDS)
    );
}

/// A game in `p0`'s main phase with `board` on their side, `hand` in hand and
/// a library of nothing but `library`.
fn nexus_game(
    board: &[CardIndex],
    hand: &[CardIndex],
    library: CardIndex,
) -> Engine<RegistryLookup> {
    let p0 = PlayerId::new(0);
    let mut e = Duel::new(SEED, library)
        .battlefield(0, board)
        .hand(0, hand)
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, p0);
    e
}

/// "This land is every nonbasic land type", so what asks for a Gate finds it:
/// Baldur's Gate counts it among the other Gates (a player asked for exactly
/// this), beside a Guildgate, and pays with two Forests.
#[test]
fn baldurs_gate_counts_the_nexus_among_the_other_gates() {
    use baylee_core::generated::index;
    let p0 = PlayerId::new(0);
    let mut e = nexus_game(
        &[
            index::BALDUR_S_GATE,
            index::PLANAR_NEXUS,
            index::BOROS_GUILDGATE,
            forest(),
            forest(),
        ],
        &[],
        forest(),
    );
    let forests = all_on_battlefield(&e, p0, forest());
    tap_mana_where(&mut e, p0, |id| forests.contains(&id));
    activate(&mut e, p0, index::BALDUR_S_GATE, 1);
    e.apply(p0, PlayerAction::ChooseColor(ManaColor::Green))
        .unwrap();
    assert_eq!(
        e.state().players[0].mana_pool.available(ManaColor::Green),
        2,
        "the Nexus and the Guildgate"
    );
}

/// Gond Gate reflects "any color that a Gate you control could produce", and
/// the Nexus could produce every one. Without it Gond Gate alone has none.
#[test]
fn gond_gate_reflects_what_the_nexus_could_produce() {
    use baylee_core::generated::index;
    let p0 = PlayerId::new(0);
    let mut e = nexus_game(&[index::GOND_GATE, index::PLANAR_NEXUS], &[], forest());
    activate(&mut e, p0, index::GOND_GATE, 1);
    let Pending::ChooseColor { options, .. } = e.pending().clone() else {
        panic!("which colour, got {:?}", e.pending())
    };
    assert_eq!(options.len(), 5);
}

/// Every card that wants a Gate to enter, to be tapped or to be found takes
/// the Nexus: Guild Summit draws for it, Gateway Sneak slips past, Crackling
/// Perimeter taps it, and Maze's End may put it onto the battlefield.
#[test]
fn a_gate_that_enters_is_tapped_or_is_searched_for_may_be_the_nexus() {
    use baylee_core::generated::index;
    let p0 = PlayerId::new(0);
    let mut e = nexus_game(
        &[
            index::GUILD_SUMMIT,
            index::GATEWAY_SNEAK,
            index::CRACKLING_PERIMETER,
        ],
        &[index::PLANAR_NEXUS],
        forest(),
    );
    let cards = |e: &Engine<RegistryLookup>| e.state().zones.list(ZoneLocation::Hand(p0)).len();
    let held = cards(&e);
    let nexus = play_land(&mut e, p0, index::PLANAR_NEXUS);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(cards(&e), held, "the Nexus left the hand and a card came");
    let sneak = on_battlefield(&e, p0, index::GATEWAY_SNEAK).unwrap();
    assert!(
        e.state()
            .object(sneak)
            .unwrap()
            .characteristics()
            .keywords
            .contains(baylee_cards_dsl::KeywordSet::UNBLOCKABLE),
        "a Gate entered"
    );
    activate(&mut e, p0, index::CRACKLING_PERIMETER, 0);
    if let Pending::ChooseCards { options, .. } | Pending::ChooseTargets { options, .. } =
        e.pending().clone()
    {
        assert_eq!(options, vec![nexus]);
        e.apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![nexus],
            },
        )
        .unwrap();
    }
    assert!(is_tapped(&e, nexus), "tapped as an untapped Gate");

    let mut e = nexus_game(
        &[index::MAZE_S_END, forest(), forest(), forest()],
        &[],
        index::PLANAR_NEXUS,
    );
    let forests = all_on_battlefield(&e, p0, forest());
    tap_mana_where(&mut e, p0, |id| forests.contains(&id));
    activate(&mut e, p0, index::MAZE_S_END, 1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    e.apply(
        p0,
        PlayerAction::ChooseObjects {
            objects: vec![options[0]],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert!(on_battlefield(&e, p0, index::PLANAR_NEXUS).is_some());
}

/// The Nexus is one of the ten Gates Maze's End counts by name, and a Locus
/// for Cloudpost.
#[test]
fn the_nexus_is_counted_as_a_locus_and_a_gate_by_name() {
    use baylee_core::generated::index;
    let p0 = PlayerId::new(0);
    let mut e = nexus_game(&[index::CLOUDPOST, index::PLANAR_NEXUS], &[], forest());
    activate(&mut e, p0, index::CLOUDPOST, 0);
    assert_eq!(
        e.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        2
    );

    let mut e = nexus_game(
        &[
            index::MAZE_S_END,
            forest(),
            forest(),
            forest(),
            index::PLANAR_NEXUS,
            index::BASILISK_GATE,
            index::HEAP_GATE,
            index::GOND_GATE,
            index::AZORIUS_GUILDGATE,
            index::BOROS_GUILDGATE,
            index::DIMIR_GUILDGATE,
            index::GOLGARI_GUILDGATE,
            index::GRUUL_GUILDGATE,
            index::IZZET_GUILDGATE,
        ],
        &[],
        forest(),
    );
    let forests = all_on_battlefield(&e, p0, forest());
    tap_mana_where(&mut e, p0, |id| forests.contains(&id));
    activate(&mut e, p0, index::MAZE_S_END, 1);
    pass_until(&mut e, |e| {
        stack_is_empty(e)
            || matches!(
                e.pending(),
                Pending::ChooseCards { .. } | Pending::GameOver(_)
            )
    });
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        e.apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
            .unwrap();
        pass_until(&mut e, |e| {
            stack_is_empty(e) || matches!(e.pending(), Pending::GameOver(_))
        });
    }
    assert!(
        matches!(e.pending(), Pending::GameOver(_)),
        "nine Gates and the Nexus are ten names, got {:?}",
        e.pending()
    );
}
