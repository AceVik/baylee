//! `crates/cards/sets/2003/src/lgn/dermoplasm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn dermoplasm() -> CardIndex {
    card_index("963d4712-51b2-4102-9626-d810e4696b70")
}

fn cast_dermoplasm_face_down(e: &mut Engine<RegistryLookup>) -> ObjectId {
    lk::float(e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(e, lk::P0, dermoplasm());
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let morph = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Disguise))
            .expect("morph cast offered");
        e.apply(lk::P0, PlayerAction::ChooseMode(morph)).unwrap();
    }
    lk::settle(e);
    lk::obj(e, lk::P0, dermoplasm())
}

/// Dermoplasm ({2}{U} 1/1 Shapeshifter, Flying, Morph {2}{U}{U}):
/// "When this creature is turned face up, you may put a creature card with a
/// morph ability from your hand onto the battlefield face up. If you do, return
/// this creature to its owner's hand."
#[test]
fn dermoplasm_puts_morph_creature_face_up_and_bounces_self_only_if_chosen() {
    // Accepting: offers Exalted Angel (has morph), excludes Hill Giant (no morph),
    // puts Angel onto battlefield face up and returns Dermoplasm to hand.
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[dermoplasm(), index::EXALTED_ANGEL, index::HILL_GIANT],
        &[],
    );
    let angel = in_hand(&e, lk::P0, index::EXALTED_ANGEL).unwrap();
    let giant = in_hand(&e, lk::P0, index::HILL_GIANT).unwrap();
    let dermo = cast_dermoplasm_face_down(&mut e);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 2)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: dermo,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    assert!(keywords(&e, dermo).contains(KeywordSet::FLYING));
    pass_until(&mut e, |e| matches!(e.pending(), Pending::ChooseCards { .. }));

    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((min, max), (0, 1));
    assert!(options.contains(&angel), "creature with morph is eligible");
    assert!(!options.contains(&giant), "creature without morph is excluded");

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![angel],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    let angel_bf = lk::obj(&e, lk::P0, index::EXALTED_ANGEL);
    assert!(
        !e.state()
            .object(angel_bf)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN),
        "Exalted Angel entered face up"
    );
    assert_eq!(pt(&e, angel_bf), (4, 5));
    assert!(on_battlefield(&e, lk::P0, dermoplasm()).is_none());
    assert!(in_hand(&e, lk::P0, dermoplasm()).is_some());

    // Declining: leaves Exalted Angel in hand and keeps Dermoplasm on the battlefield.
    let mut e_no = lk::game(
        SEED,
        &[],
        &[],
        &[dermoplasm(), index::EXALTED_ANGEL],
        &[],
    );
    let dermo_no = cast_dermoplasm_face_down(&mut e_no);
    lk::float(
        &mut e_no,
        lk::P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 2)],
    );
    e_no.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: dermo_no,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    pass_until(&mut e_no, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e_no.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut e_no);

    assert!(on_battlefield(&e_no, lk::P0, dermoplasm()).is_some());
    assert!(in_hand(&e_no, lk::P0, index::EXALTED_ANGEL).is_some());
}
