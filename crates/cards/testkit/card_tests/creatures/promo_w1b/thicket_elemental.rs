//! `crates/cards/sets/2000/src/inv/thicket_elemental.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn thicket_elemental() -> CardIndex {
    card_index("a85390b6-e90b-4d0c-9573-eb67ce01a0aa")
}

/// Puts `card` from P0's hand on top of P0's library for deterministic reveals.
fn put_on_top(e: &mut Engine<RegistryLookup>, card: ObjectId) {
    e.dev_state_mut(lk::P0)
        .unwrap()
        .move_object(
            card,
            ZoneLocation::Library(lk::P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .expect("move card to top of library");
    e.refresh_offer();
}

/// Thicket Elemental ({3}{G}{G} 4/4 Elemental, Kicker {1}{G}):
/// unkicked does not trigger; kicked asks "you may" — accepting reveals past
/// noncreatures until a creature card, puts it onto the battlefield, and
/// shuffles the rest back; declining leaves the library untouched.
#[test]
fn thicket_elemental_kicked_reveals_creature_onto_battlefield_and_respects_may() {
    // Unkicked: does not trigger even with a creature on top of the library.
    let mut e_base = lk::game(
        SEED,
        &[],
        &[],
        &[thicket_elemental(), index::HILL_GIANT],
        &[],
    );
    let base_giant = in_hand(&e_base, lk::P0, index::HILL_GIANT).unwrap();
    put_on_top(&mut e_base, base_giant);
    lk::float(
        &mut e_base,
        lk::P0,
        &[(ManaColor::Green, 3), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e_base, lk::P0, thicket_elemental());
    lk::yes_no(&mut e_base, false);
    lk::settle(&mut e_base);
    assert!(on_battlefield(&e_base, lk::P0, thicket_elemental()).is_some());
    assert!(on_battlefield(&e_base, lk::P0, index::HILL_GIANT).is_none());

    // Kicked and accepted: skips a Forest on top, puts Hill Giant onto battlefield,
    // and shuffles the revealed Forest back into the library.
    let mut e_yes = lk::game(
        SEED,
        &[],
        &[],
        &[thicket_elemental(), index::HILL_GIANT, forest()],
        &[],
    );
    let yes_giant = in_hand(&e_yes, lk::P0, index::HILL_GIANT).unwrap();
    let top_forest = in_hand(&e_yes, lk::P0, forest()).unwrap();
    put_on_top(&mut e_yes, yes_giant);
    put_on_top(&mut e_yes, top_forest);
    let lib_before = library_size(&e_yes, lk::P0);

    lk::float(
        &mut e_yes,
        lk::P0,
        &[(ManaColor::Green, 3), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e_yes, lk::P0, thicket_elemental());
    lk::yes_no(&mut e_yes, true);
    pass_until(&mut e_yes, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            }
        )
    });
    lk::yes_no(&mut e_yes, true);
    lk::settle(&mut e_yes);

    assert!(on_battlefield(&e_yes, lk::P0, thicket_elemental()).is_some());
    assert!(on_battlefield(&e_yes, lk::P0, index::HILL_GIANT).is_some());
    assert_eq!(
        library_size(&e_yes, lk::P0),
        lib_before - 1,
        "only the creature left the library; the revealed Forest was shuffled back"
    );

    // Kicked and declined: "you may" lets the controller decline the reveal.
    let mut e_no = lk::game(
        SEED,
        &[],
        &[],
        &[thicket_elemental(), index::HILL_GIANT],
        &[],
    );
    let no_giant = in_hand(&e_no, lk::P0, index::HILL_GIANT).unwrap();
    put_on_top(&mut e_no, no_giant);
    let lib_no_before = library_size(&e_no, lk::P0);

    lk::float(
        &mut e_no,
        lk::P0,
        &[(ManaColor::Green, 3), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e_no, lk::P0, thicket_elemental());
    lk::yes_no(&mut e_no, true);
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

    assert!(on_battlefield(&e_no, lk::P0, index::HILL_GIANT).is_none());
    assert_eq!(library_size(&e_no, lk::P0), lib_no_before);
}
