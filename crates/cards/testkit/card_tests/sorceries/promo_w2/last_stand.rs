//! `Last Stand` (`APC`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{color::Color, generated::index, generated::subtypes};

fn last_stand() -> CardIndex {
    card_index("4d2a465e-9ebd-4002-b6cd-e0eab08bad54")
}

/// `Last Stand` executes all five basic-land-type clauses in order: target
/// opponent loses 2 life per Swamp, target creature takes damage per Mountain,
/// creates 1/1 green Saprolings per Forest, gains 2 life per Plains, and draws
/// then discards cards equal to your Islands.
#[test]
fn last_stand_scales_all_five_clauses_by_basic_land_types() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    // P0 controls: 2 Swamps, 2 Mountains, 1 Forest, 1 Plains, 1 Island.
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                plains(),
                island(),
                swamp(),
                swamp(),
                mountain(),
                mountain(),
                forest(),
            ],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .hand(0, &[last_stand(), sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let opp_bear = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let keep_ring = in_hand(&engine, p0, sol_ring()).unwrap();
    let lib_before = library_size(&engine, p0);

    cast_from_hand(&mut engine, p0, last_stand());
    let Pending::ChoosePlayer { options, .. } = engine.pending().clone() else {
        panic!("expected opponent target, got {:?}", engine.pending());
    };
    assert_eq!(options, vec![p1]);
    engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected creature second target, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(options, vec![opp_bear]);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_bear],
                players: vec![],
            },
        )
        .unwrap();

    // P0 had 1 card in hand (Sol Ring), drew 1 (1 Island) -> 2 cards, must keep 1 (discard 1).
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, min, max, prompt), (p0, 1, 1, ChoicePrompt::Keep));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![keep_ring],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(
        life_of(&engine, p1),
        16,
        "2 Swamps -> opponent loses 4 life"
    );
    assert_eq!(
        engine.state().object(opp_bear).unwrap().zone,
        Zone::Graveyard,
        "2 Mountains -> 2 lethal damage to 2/2 Bear"
    );
    let saprolings = tokens_of(&engine, p0);
    assert_eq!(saprolings.len(), 1, "1 Forest -> 1 Saproling");
    let sap = engine.state().object(saprolings[0]).unwrap();
    assert_eq!(pt(&engine, saprolings[0]), (1, 1));
    assert!(sap.characteristics().colors.contains(Color::Green));
    assert!(
        sap.characteristics()
            .subtypes
            .contains(subtypes::creature::SAPROLING)
    );
    assert_eq!(life_of(&engine, p0), 22, "1 Plains -> caster gains 2 life");
    assert_eq!(
        library_size(&engine, p0),
        lib_before - 1,
        "1 Island -> drew 1"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)),
        &[keep_ring],
        "kept Sol Ring and discarded the other card"
    );
}
