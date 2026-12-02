//! `crates/cards/sets/2003/src/lgn/chromeshell_crab.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn chromeshell_crab() -> CardIndex {
    card_index("8cbac2e8-5755-433b-9f42-7fd5c214aab3")
}

fn cast_crab_face_down(e: &mut Engine<RegistryLookup>) -> ObjectId {
    lk::float(e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(e, lk::P0, chromeshell_crab());
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let morph = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Disguise))
            .expect("morph cast offered");
        e.apply(lk::P0, PlayerAction::ChooseMode(morph)).unwrap();
    }
    lk::settle(e);
    lk::obj(e, lk::P0, chromeshell_crab())
}

/// Chromeshell Crab ({4}{U} 3/3 Crab Beast, Morph {4}{U}):
/// "When this creature is turned face up, you may exchange control of target
/// creature you control and target creature an opponent controls."
#[test]
fn chromeshell_crab_exchanges_control_when_turned_face_up_and_respects_may() {
    // Accepting the exchange swaps your Grizzly Bears for opponent's Hill Giant.
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[chromeshell_crab()],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    let crab = cast_crab_face_down(&mut e);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 4)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: crab,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[bears], &[]);
    lk::aim(&mut e, &[giant], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(pt(&e, crab), (3, 3));
    assert!(on_battlefield(&e, lk::P0, index::HILL_GIANT).is_some());
    assert!(on_battlefield(&e, lk::P1, index::GRIZZLY_BEARS).is_some());

    // Declining keeps control unchanged.
    let mut e_no = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[chromeshell_crab()],
        &[],
    );
    let bears_no = lk::obj(&e_no, lk::P0, index::GRIZZLY_BEARS);
    let giant_no = lk::obj(&e_no, lk::P1, index::HILL_GIANT);
    let crab_no = cast_crab_face_down(&mut e_no);

    lk::float(
        &mut e_no,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 4)],
    );
    e_no.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: crab_no,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    pass_until(&mut e_no, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e_no, &[bears_no], &[]);
    lk::aim(&mut e_no, &[giant_no], &[]);
    pass_until(&mut e_no, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut e_no, false);
    lk::settle(&mut e_no);

    assert!(on_battlefield(&e_no, lk::P0, index::GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&e_no, lk::P1, index::HILL_GIANT).is_some());
}
