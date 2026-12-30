//! `cards/artifacts/mv_4/entropic_battlecruiser.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn entropic_battlecruiser() -> CardIndex {
    card_index("90c5ea2b-d004-4219-b60c-d51bc1a5ee6b")
}

/// Stations `craft` by tapping `helper` via ability `0` (`CR 702.184a`).
fn station_with(
    engine: &mut Engine<RegistryLookup>,
    p: PlayerId,
    craft: CardIndex,
    helper: ObjectId,
) {
    activate(engine, p, craft, 0);
    let Pending::ChooseCards { prompt, .. } = engine.pending() else {
        panic!(
            "expected Station CostTap choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(*prompt, ChoicePrompt::CostTap);
    engine
        .apply(
            p,
            PlayerAction::ChooseObjects {
                objects: vec![helper],
            },
        )
        .unwrap();
    pass_until(engine, stack_is_empty);
}

/// Entropic Battlecruiser (90c5ea2b-d004-4219-b60c-d51bc1a5ee6b) — {3}{B} Artifact — Spacecraft (3/10):
/// Station; 1+ | Whenever an opponent discards a card, they lose 3 life;
/// 8+ | Flying, deathtouch / Whenever this Spacecraft attacks, each opponent discards a card.
/// Each opponent who can't loses 3 life.
///
/// Stations across 1+ and 8+, verifies creature animation + flying/deathtouch at 8+,
/// and confirms that an opponent with a card in hand discards it on attack and loses
/// 3 life from the 1+ discard trigger (without also triggering the "who can't" loss).
#[test]
fn entropic_battlecruiser_stations_to_creature_and_forces_discard_drain_on_attack() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[entropic_battlecruiser(), hill_giant(), hill_giant()])
        .hand(1, &[swamp()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let cruiser = on_battlefield(&engine, p0, entropic_battlecruiser()).unwrap();
    let giants: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .and_then(|o| o.card)
                .is_some_and(|c| c.index == hill_giant())
        })
        .collect();
    assert_eq!(giants.len(), 2);
    assert!(
        !engine
            .state()
            .object(cruiser)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::CREATURE),
        "starts as a non-creature Spacecraft"
    );

    // First Hill Giant (3 power) -> 3 counters: reaches 1+, still below 8+ creature threshold.
    station_with(&mut engine, p0, entropic_battlecruiser(), giants[0]);
    assert_eq!(counters_on(&engine, cruiser, CounterKind::Charge), 3);
    assert!(
        !engine
            .state()
            .object(cruiser)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::CREATURE),
        "below 8 charge counters it is still not a creature"
    );

    // Top up to 5 + second Hill Giant (3 power) -> 8 counters: becomes 3/10 flying deathtouch creature.
    set_counters(&mut engine, cruiser, CounterKind::Charge, 5);
    station_with(&mut engine, p0, entropic_battlecruiser(), giants[1]);
    assert_eq!(counters_on(&engine, cruiser, CounterKind::Charge), 8);
    assert!(
        engine
            .state()
            .object(cruiser)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::CREATURE)
    );
    assert_eq!(pt(&engine, cruiser), (3, 10));
    assert!(keywords(&engine, cruiser).contains(KeywordSet::FLYING.union(KeywordSet::DEATHTOUCH)));

    // Advance to p0's next combat so summoning sickness clears, keep p1 at exactly 1 card in hand.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));
    while engine.state().zones.list(ZoneLocation::Hand(p1)).len() > 1 {
        let extra = *engine
            .state()
            .zones
            .list(ZoneLocation::Hand(p1))
            .last()
            .unwrap();
        let _ = engine.dev_state_mut(p0).unwrap().move_object(
            extra,
            ZoneLocation::Graveyard(p1),
            ZonePosition::Top,
            Cause::Effect,
        );
    }
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p1)).len(), 1);
    let p1_life_before = engine.state().players[1].life;

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(cruiser, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards { .. } | Pending::ChooseBlockers { .. }
        )
    });
    if let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    {
        engine
            .apply(
                player,
                PlayerAction::ChooseObjects {
                    objects: vec![options[0]],
                },
            )
            .unwrap();
    }
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p1)).len(),
        0,
        "p1 discarded their card"
    );
    assert_eq!(
        engine.state().players[1].life,
        p1_life_before - 3,
        "p1 loses 3 life from the 1+ discard trigger and 0 from 'who can't'"
    );
}

/// When an opponent has an empty hand as stationed Entropic Battlecruiser (8+) attacks,
/// they can't discard a card and therefore lose 3 life from "Each opponent who can't loses 3 life."
#[test]
fn entropic_battlecruiser_drains_empty_handed_opponent_who_cannot_discard() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[entropic_battlecruiser()])
        .start();
    keep_mulligans(&mut engine);
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));

    let cruiser = on_battlefield(&engine, p0, entropic_battlecruiser()).unwrap();
    set_counters(&mut engine, cruiser, CounterKind::Charge, 8);
    while let Some(&c) = engine.state().zones.list(ZoneLocation::Hand(p1)).last() {
        let _ = engine.dev_state_mut(p0).unwrap().move_object(
            c,
            ZoneLocation::Library(p1),
            ZonePosition::Bottom,
            Cause::Effect,
        );
    }
    assert!(engine.state().zones.list(ZoneLocation::Hand(p1)).is_empty());
    let before = engine.state().players[1].life;

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(cruiser, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });

    assert_eq!(
        engine.state().players[1].life,
        before - 3,
        "empty-handed opponent loses 3 life because they cannot discard"
    );
}

#[test]
fn the_first_opponents_discard_stays_hidden_until_the_second_has_chosen() {
    use legends_kit::{self as lk, P0, P1};
    let last = PlayerId::new(2);
    let mut e = Duel::table(SEED, forest(), 3)
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[entropic_battlecruiser()])
        .hand(1, &[island()])
        .hand(2, &[swamp()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let cruiser = lk::obj(&e, P0, entropic_battlecruiser());
    lk::set_counters(&mut e, cruiser, CounterKind::Charge, 8);
    assert!(walk_to_own_main(&mut e, P1));
    assert!(walk_to_own_main(&mut e, P0));
    lk::team_attack(&mut e, &[cruiser]);
    let (first, options) = lk::card_choice(&mut e);
    assert_eq!(first, P1);
    let card = options[0];
    lk::choose(&mut e, &[card]);
    let (second, options) = lk::card_choice(&mut e);
    assert_eq!(second, last);
    assert_eq!(lk::zone_of(&e, card), Zone::Hand);
    let held = e.held_choices();
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].player, P1);
    assert!(held[0].object.is_none());
    lk::choose(&mut e, &[options[0]]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, card), Zone::Graveyard);
    assert_eq!((lk::life(&e, P1), lk::life(&e, last)), (17, 17));
}
