//! `crates/cards/sets/2005/src/psal/thelonite_hermit.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::subtypes;

fn thelonite_hermit() -> CardIndex {
    card_index("69d2e5f3-2f4d-4a36-bcd5-181164ecd894")
}

/// Thelonite Hermit ({3}{G} 1/1 Elf Shaman):
/// "All Saprolings get +1/+1."
/// "Morph {3}{G}{G}."
/// "When this creature is turned face up, create four 1/1 green Saproling
/// creature tokens."
#[test]
fn thelonite_hermit_morphs_makes_four_saprolings_and_pumps_all_saprolings() {
    let mut e = lk::game(SEED, &[], &[], &[thelonite_hermit()], &[]);

    // Float {3}{G} so both normal and Morph modes are offered, then choose Morph ({3}).
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, lk::P0, thelonite_hermit());
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let morph = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Disguise))
            .expect("morph mode offered");
        e.apply(lk::P0, PlayerAction::ChooseMode(morph)).unwrap();
    }
    lk::settle(&mut e);

    let hermit = lk::obj(&e, lk::P0, thelonite_hermit());
    assert!(
        e.state()
            .object(hermit)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, hermit), (2, 2));

    // Turn face up for {3}{G}{G} -> creates four 1/1 Saprolings pumped to 2/2 by Hermit.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 2), (ManaColor::Colorless, 3)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: hermit,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(
        !e.state()
            .object(hermit)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, hermit), (1, 1), "Hermit is not a Saproling");

    let saprolings: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| {
            e.state().object(*id).is_some_and(|o| {
                o.controller == lk::P0
                    && o.card.is_none()
                    && o.characteristics()
                        .subtypes
                        .contains(subtypes::creature::SAPROLING)
            })
        })
        .collect();
    assert_eq!(saprolings.len(), 4);
    for tok in saprolings {
        assert_eq!(pt(&e, tok), (2, 2), "Saprolings get +1/+1 from Hermit");
    }
}

#[test]
fn thelonite_hermit_includes_a_kindred_artifact() {
    super::legends_kit::kindred_static(baylee_core::generated::index::THELONITE_HERMIT);
}
