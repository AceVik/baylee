//! `cards/lands/urza_s_saga.rs`, played (report 01a23e82).
//!
//! Urza's Saga, chapter III: "Search your library for an artifact card with
//! mana cost {0} or {1}, put it onto the battlefield, then shuffle." The test
//! is on the mana *cost*: Walking Ballista ({X}{X}, mana value 0 in the
//! library) and Treasure Vault (an artifact land with no mana cost at all)
//! have a mana value of 0 but no such cost, so only Mox Opal ({0}) and
//! Sol Ring ({1}) are offered.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn urza_s_saga() -> CardIndex {
    card_index("4c6a0c30-b547-4eff-8ff4-0ca25803c076")
}

fn treasure_vault() -> CardIndex {
    card_index("3c43efd6-b1a8-452c-ae20-9a936c3340ab")
}

fn hand_to_library_bottom(
    engine: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    card: CardIndex,
) -> ObjectId {
    let id = in_hand(engine, seat, card).expect("the card starts in hand");
    engine
        .state
        .move_object(
            id,
            ZoneLocation::Library(seat),
            baylee_engine::zone::ZonePosition::Bottom,
            baylee_engine::event::Cause::Effect,
        )
        .expect("the harness moves a card");
    id
}

#[test]
#[ignore = "card: Urza's Saga reads mana value, not mana cost, report 01a23e82"]
fn urza_s_saga_chapter_three_offers_only_artifacts_with_mana_cost_zero_or_one() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(
            0,
            &[
                urza_s_saga(),
                walking_ballista(),
                treasure_vault(),
                mox_opal(),
                sol_ring(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // At the bottom, out of reach of the two draw steps before chapter III.
    let ballista = hand_to_library_bottom(&mut engine, p0, walking_ballista());
    let vault = hand_to_library_bottom(&mut engine, p0, treasure_vault());
    let opal = hand_to_library_bottom(&mut engine, p0, mox_opal());
    let ring = hand_to_library_bottom(&mut engine, p0, sol_ring());

    play_land(&mut engine, p0, urza_s_saga());
    pass_until(&mut engine, stack_is_empty);
    let saga = on_battlefield(&engine, p0, urza_s_saga()).expect("the Saga");
    assert_eq!(counters_on(&engine, saga, CounterKind::Lore), 1);

    // Lore counters arrive after p0's draw step: chapters II and III come on
    // p0's next two turns.
    for _ in 0..2 {
        reach_their_main_phase(&mut engine, p1);
        reach_their_main_phase(&mut engine, p0);
        pass_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. }) || stack_is_empty(e)
        });
    }
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        mut options,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        unreachable!("chapter III searches the library")
    };
    assert_eq!(prompt, ChoicePrompt::SearchLibrary);
    options.sort();
    let mut want = vec![opal, ring];
    want.sort();
    assert_eq!(
        options, want,
        "only Mox Opal and Sol Ring; not Walking Ballista {ballista:?} or Treasure Vault {vault:?}"
    );
}
