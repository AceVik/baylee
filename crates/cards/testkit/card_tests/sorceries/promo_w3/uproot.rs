//! `cards/sorceries/promo_w3/uproot.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::{index, subtypes};

// oracle_id = "891d5c5e-3d4d-4183-b9fd-ab694639d1c3"
fn uproot() -> CardIndex {
    card_index("891d5c5e-3d4d-4183-b9fd-ab694639d1c3")
}

/// `Uproot` (`{3}{G}`, Sorcery — Arcane): puts target land (and only lands) on
/// top of its owner's library so they draw it on their next draw step.
#[test]
fn uproot_puts_target_land_on_top_of_owners_library() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), forest()])
        .battlefield(1, &[plains(), index::GRIZZLY_BEARS])
        .hand(0, &[uproot()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let spell_id = in_hand(&engine, p0, uproot()).unwrap();
    assert!(
        engine
            .state()
            .object(spell_id)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(subtypes::spell::ARCANE),
        "Uproot has the Arcane subtype"
    );

    let p1_plains = on_battlefield(&engine, p1, plains()).unwrap();
    let p1_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    cast_from_hand(&mut engine, p0, uproot());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected land target choice for Uproot, got {:?}",
            engine.pending()
        );
    };
    assert!(options.contains(&p1_plains));
    assert!(
        !options.contains(&p1_bears),
        "nonland permanents cannot be targeted by Uproot"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p1_plains],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(p1_plains).unwrap().zone,
        Zone::Library
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(p1)).last(),
        Some(&p1_plains),
        "uprooted Plains sits on top of P1's library"
    );

    // On P1's draw step, P1 draws the uprooted Plains.
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(
        engine.state().object(p1_plains).unwrap().zone,
        Zone::Hand,
        "P1 drew the uprooted Plains on their next draw step"
    );
}
