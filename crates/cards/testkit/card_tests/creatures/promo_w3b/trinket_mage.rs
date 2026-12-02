//! `crates/cards/sets/2004/src/5dn/trinket_mage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn trinket_mage() -> CardIndex {
    card_index("ffc95093-24a2-4616-a44a-24788e8df9c8")
}

/// Trinket Mage ({2}{U} 2/2 Human Wizard):
/// "When this creature enters, you may search your library for an artifact
/// card with mana value 1 or less, reveal that card, put it into your hand,
/// then shuffle."
#[test]
fn trinket_mage_may_search_for_mv_one_or_less_artifact_and_excludes_mv_two() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[trinket_mage(), sol_ring(), darksteel_pendant()],
        &[],
    );
    let ring = in_hand(&e, lk::P0, sol_ring()).unwrap();
    let pendant = in_hand(&e, lk::P0, darksteel_pendant()).unwrap();
    {
        let state = e.dev_state_mut(lk::P0).unwrap();
        state
            .move_object(
                ring,
                ZoneLocation::Library(lk::P0),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
        state
            .move_object(
                pendant,
                ZoneLocation::Library(lk::P0),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
    }
    e.refresh_offer();

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, trinket_mage());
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
        panic!("expected artifact search choice, got {:?}", e.pending());
    };
    assert_eq!(options, vec![ring], "only MV <= 1 artifact is offered");
    assert!(!options.contains(&pendant), "MV 2 artifact is excluded");
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![ring],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(on_battlefield(&e, lk::P0, trinket_mage()).is_some());
    assert!(in_hand(&e, lk::P0, sol_ring()).is_some());

    // Declining "you may" skips the search.
    let mut e_no = lk::game(SEED, &[], &[], &[trinket_mage(), sol_ring()], &[]);
    let ring_no = in_hand(&e_no, lk::P0, sol_ring()).unwrap();
    e_no.dev_state_mut(lk::P0)
        .unwrap()
        .move_object(
            ring_no,
            ZoneLocation::Library(lk::P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    e_no.refresh_offer();

    lk::float(
        &mut e_no,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e_no, lk::P0, trinket_mage());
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
    assert!(in_hand(&e_no, lk::P0, sol_ring()).is_none());
}
