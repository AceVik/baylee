//! `Filigree Fracture` — `{2}{G}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn filigree_fracture() -> CardIndex {
    card_index("e2376660-20f2-4474-b6fd-d270e0e6a31e")
}

/// Oracle: "Destroy target artifact or enchantment. If that permanent was blue or
/// black, draw a card."
#[test]
fn filigree_fracture_draws_only_when_destroyed_permanent_was_blue_or_black() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[filigree_fracture(), filigree_fracture()])
        .battlefield(
            0,
            &[forest(), forest(), forest(), forest(), forest(), forest()],
        )
        .battlefield(1, &[sol_ring(), rhystic_study(), index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p1, sol_ring()).unwrap();
    let study = on_battlefield(&engine, p1, rhystic_study()).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    // Target colorless Sol Ring: destroyed, zero cards drawn.
    let hand_before_ring = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    let lib_before_ring = library_size(&engine, p0);
    cast_from_hand(&mut engine, p0, filigree_fracture());
    let options = aim_at(&mut engine, p0, ring);
    assert!(options.contains(&ring));
    assert!(options.contains(&study));
    assert!(!options.contains(&bears), "creature cannot be targeted");
    partials_w1b_kit::drive(
        &mut engine,
        |e| stack_is_empty(e) && matches!(e.pending(), Pending::Priority { .. }),
        |_, pending| match pending {
            Pending::YesNo { .. } => Some(PlayerAction::YesNo(false)),
            _ => None,
        },
    );

    assert_eq!(partials_w1b_kit::zone_of(&engine, ring), Zone::Graveyard);
    assert_eq!(library_size(&engine, p0), lib_before_ring);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before_ring - 1
    );

    // Target blue Rhystic Study: destroyed and draws a card.
    let hand_before_study = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    let lib_before_study = library_size(&engine, p0);
    cast_from_hand(&mut engine, p0, filigree_fracture());
    aim_at(&mut engine, p0, study);
    partials_w1b_kit::drive(
        &mut engine,
        |e| stack_is_empty(e) && matches!(e.pending(), Pending::Priority { .. }),
        |_, pending| match pending {
            Pending::YesNo { .. } => Some(PlayerAction::YesNo(false)),
            _ => None,
        },
    );

    assert_eq!(partials_w1b_kit::zone_of(&engine, study), Zone::Graveyard);
    assert_eq!(library_size(&engine, p0), lib_before_study - 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before_study,
        "spent 1 card and drew 1 card because Rhystic Study was blue"
    );
}
