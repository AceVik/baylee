//! `crates/cards/sets/2005/src/rav/necroplasm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn necroplasm() -> CardIndex {
    card_index("aa1c40fb-c230-4e7f-99b1-4e2e8c39a168")
}

/// Necroplasm ({1}{B}{B} 1/1 Ooze):
/// "At the beginning of your upkeep, put a +1/+1 counter on this creature."
/// "At the beginning of your end step, destroy each creature with mana value
/// equal to the number of +1/+1 counters on this creature."
/// "Dredge 2."
#[test]
fn necroplasm_grows_each_upkeep_and_destroys_matching_mv_creatures_at_end_step() {
    let mut e = lk::game(
        SEED,
        &[necroplasm()],
        &[index::SAVANNAH_LIONS, index::GRIZZLY_BEARS],
        &[],
        &[],
    );
    let ooze = lk::obj(&e, lk::P0, necroplasm());
    let lions = lk::obj(&e, lk::P1, index::SAVANNAH_LIONS);
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    // Turn 1 upkeep put 1 +1/+1 counter on Necroplasm (2/2).
    assert_eq!(counters_on(&e, ooze, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, ooze), (2, 2));

    // Passing through P0's Turn 1 end step destroys MV 1 Savannah Lions, spares MV 2 & MV 3.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(lk::zone_of(&e, lions), Zone::Graveyard, "MV 1 destroyed");
    assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield, "MV 2 survives");
    assert_eq!(lk::zone_of(&e, ooze), Zone::Battlefield, "MV 3 survives");

    // Turn 2 upkeep adds 2nd counter -> Turn 2 end step destroys MV 2 Grizzly Bears.
    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(counters_on(&e, ooze, CounterKind::P1P1), 2);
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard, "MV 2 destroyed");
    assert_eq!(
        lk::zone_of(&e, ooze),
        Zone::Battlefield,
        "MV 3 still survives"
    );
}

#[test]
fn necroplasm_dredge_2_mills_two_and_returns_to_hand() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[necroplasm(), index::REACH_THROUGH_MISTS],
        &[],
    );
    let ooze = in_hand(&e, lk::P0, necroplasm()).unwrap();
    bury(&mut e, &[ooze]);
    let lib_before = library_size(&e, lk::P0);

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, lk::P0, index::REACH_THROUGH_MISTS);
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::Dredge,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options, vec![ooze]);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![ooze],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, ooze), Zone::Hand);
    assert_eq!(
        library_size(&e, lk::P0),
        lib_before - 2,
        "Dredge 2 milled 2"
    );
}
