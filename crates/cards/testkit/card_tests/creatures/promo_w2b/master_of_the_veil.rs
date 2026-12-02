//! `crates/cards/sets/2003/src/lgn/master_of_the_veil.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn master_of_the_veil() -> CardIndex {
    card_index("ee9104d5-3583-4549-8dd0-5b69274f4b4f")
}

fn cast_master_face_down(e: &mut Engine<RegistryLookup>) -> ObjectId {
    lk::float(e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(e, lk::P0, master_of_the_veil());
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let morph = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Disguise))
            .expect("morph cast offered");
        e.apply(lk::P0, PlayerAction::ChooseMode(morph)).unwrap();
    }
    lk::settle(e);
    lk::obj(e, lk::P0, master_of_the_veil())
}

/// Master of the Veil ({2}{U}{U} 2/3 Human Wizard, Morph {2}{U}):
/// "When this creature is turned face up, you may turn target creature with a
/// morph ability face down."
#[test]
fn master_of_the_veil_turns_target_morph_creature_face_down_and_respects_may() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::EXALTED_ANGEL],
        &[master_of_the_veil()],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let angel = lk::obj(&e, lk::P1, index::EXALTED_ANGEL);
    let master = cast_master_face_down(&mut e);

    // Flip face up for {2}{U}: target menu includes Exalted Angel & Master, excludes Bears.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: master,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&angel), "face-up morph creature is legal");
    assert!(options.contains(&master), "face-up Master itself is legal");
    assert!(
        !options.contains(&bears),
        "creature without morph is excluded"
    );

    lk::aim(&mut e, &[angel], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert!(
        e.state()
            .object(angel)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN),
        "Exalted Angel was turned face down"
    );
    assert_eq!(pt(&e, angel), (2, 2));
    assert!(!keywords(&e, angel).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, master), (2, 3));

    // Declining "you may" leaves the targeted morph creature face up.
    let mut e_no = lk::game(
        SEED,
        &[],
        &[index::EXALTED_ANGEL],
        &[master_of_the_veil()],
        &[],
    );
    let angel_no = lk::obj(&e_no, lk::P1, index::EXALTED_ANGEL);
    let master_no = cast_master_face_down(&mut e_no);

    lk::float(
        &mut e_no,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    e_no.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: master_no,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    pass_until(&mut e_no, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e_no, &[angel_no], &[]);
    pass_until(&mut e_no, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e_no, false);
    lk::settle(&mut e_no);

    assert!(
        !e_no
            .state()
            .object(angel_no)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e_no, angel_no), (4, 5));
}
