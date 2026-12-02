//! `cards/sorceries/promo_w3/crack_the_earth.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::{index, subtypes};

// oracle_id = "eb107601-f4ff-4504-9e3f-3de63b0d9e6b"
fn crack_the_earth() -> CardIndex {
    card_index("eb107601-f4ff-4504-9e3f-3de63b0d9e6b")
}

/// `Crack the Earth` (`{R}`, Sorcery — Arcane): each player chooses any
/// permanent they control in APNAP order, then all chosen permanents are
/// sacrificed simultaneously.
#[test]
fn crack_the_earth_has_each_player_sacrifice_any_permanent_simultaneously() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), sol_ring(), index::GRIZZLY_BEARS])
        .battlefield(1, &[plains(), index::ORNITHOPTER])
        .hand(0, &[crack_the_earth()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let spell_id = in_hand(&engine, p0, crack_the_earth()).unwrap();
    assert!(
        engine
            .state()
            .object(spell_id)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(subtypes::spell::ARCANE),
        "Crack the Earth has the Arcane subtype"
    );

    let p0_mtn = on_battlefield(&engine, p0, mountain()).unwrap();
    let p0_ring = on_battlefield(&engine, p0, sol_ring()).unwrap();
    let p0_bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let p1_plains = on_battlefield(&engine, p1, plains()).unwrap();
    let p1_thopter = on_battlefield(&engine, p1, index::ORNITHOPTER).unwrap();

    cast_from_hand(&mut engine, p0, crack_the_earth());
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
        panic!("expected P0 sacrifice prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (1, 1));
    assert!(
        options.contains(&p0_mtn) && options.contains(&p0_ring) && options.contains(&p0_bears),
        "land, artifact, and creature are all legal sacrifice choices"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p0_ring],
            },
        )
        .unwrap();

    // CR 101.4: P0's chosen permanent is still on battlefield while P1 chooses.
    assert_eq!(
        engine.state().object(p0_ring).unwrap().zone,
        Zone::Battlefield,
        "P0's sacrifice waits until P1 finishes choosing"
    );

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected P1 sacrifice prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, p1);
    assert_eq!((min, max), (1, 1));
    assert!(options.contains(&p1_plains) && options.contains(&p1_thopter));

    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_thopter],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, sol_ring()).is_some());
    assert!(in_graveyard(&engine, p1, index::ORNITHOPTER).is_some());
    assert!(on_battlefield(&engine, p0, mountain()).is_some());
    assert!(on_battlefield(&engine, p0, index::GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&engine, p1, plains()).is_some());
}
