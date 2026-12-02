//! `crates/cards/sets/2003/src/lgn/imperial_hellkite.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn imperial_hellkite() -> CardIndex {
    card_index("99642419-ab24-4770-9f1c-84d2806441b5")
}

fn cast_hellkite_face_down(e: &mut Engine<RegistryLookup>) -> ObjectId {
    lk::float(e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(e, lk::P0, imperial_hellkite());
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let morph = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Disguise))
            .expect("morph cast offered");
        e.apply(lk::P0, PlayerAction::ChooseMode(morph)).unwrap();
    }
    lk::settle(e);
    lk::obj(e, lk::P0, imperial_hellkite())
}

/// Imperial Hellkite ({5}{R}{R} 6/6 Dragon, Flying, Morph {6}{R}{R}):
/// "When this creature is turned face up, you may search your library for a
/// Dragon card, reveal it, put it into your hand, then shuffle."
#[test]
fn imperial_hellkite_turns_face_up_and_may_tutor_a_dragon_to_hand() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[imperial_hellkite(), index::SHIVAN_DRAGON, index::HILL_GIANT],
        &[],
    );
    let dragon = in_hand(&e, lk::P0, index::SHIVAN_DRAGON).unwrap();
    let giant = in_hand(&e, lk::P0, index::HILL_GIANT).unwrap();
    {
        let state = e.dev_state_mut(lk::P0).unwrap();
        state
            .move_object(
                dragon,
                ZoneLocation::Library(lk::P0),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
        state
            .move_object(
                giant,
                ZoneLocation::Library(lk::P0),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
    }
    e.refresh_offer();

    let hellkite = cast_hellkite_face_down(&mut e);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 6)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: hellkite,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    assert!(keywords(&e, hellkite).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, hellkite), (6, 6));

    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            }
        )
    });
    lk::yes_no(&mut e, true);
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        panic!("expected Dragon library search, got {:?}", e.pending());
    };
    assert_eq!(options, vec![dragon], "only Dragon cards are offered");
    assert!(!options.contains(&giant));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![dragon],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(in_hand(&e, lk::P0, index::SHIVAN_DRAGON).is_some());
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    // Declining "you may" skips the search.
    let mut e_no = lk::game(
        SEED,
        &[],
        &[],
        &[imperial_hellkite(), index::SHIVAN_DRAGON],
        &[],
    );
    let dragon_no = in_hand(&e_no, lk::P0, index::SHIVAN_DRAGON).unwrap();
    e_no.dev_state_mut(lk::P0)
        .unwrap()
        .move_object(
            dragon_no,
            ZoneLocation::Library(lk::P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    e_no.refresh_offer();

    let hellkite_no = cast_hellkite_face_down(&mut e_no);
    lk::float(
        &mut e_no,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 6)],
    );
    e_no.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: hellkite_no,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    pass_until(&mut e_no, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            }
        )
    });
    lk::yes_no(&mut e_no, false);
    lk::settle(&mut e_no);

    assert!(in_hand(&e_no, lk::P0, index::SHIVAN_DRAGON).is_none());
}
