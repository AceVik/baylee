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
fn urza_s_saga_chapter_three_offers_only_artifacts_with_mana_cost_zero_or_one() {
    let (options, [ballista, vault, opal, ring]) =
        chapter_three_offers(baylee_core::preset::RULES_REVISION);
    assert_eq!(
        options,
        sorted(vec![opal, ring]),
        "only Mox Opal and Sol Ring; not Walking Ballista {ballista:?} or Treasure Vault {vault:?}"
    );
}

/// Below rules revision 1 (every record from before the fix) chapter III
/// searches as it was played: mana value at most 1, Ballista and Vault too.
#[test]
fn a_record_from_before_the_fix_searches_by_mana_value() {
    let (options, [ballista, vault, opal, ring]) = chapter_three_offers(0);
    assert_eq!(options, sorted(vec![ballista, vault, opal, ring]));
}

fn sorted(mut ids: Vec<ObjectId>) -> Vec<ObjectId> {
    ids.sort();
    ids
}

/// What chapter III offers at `revision`, sorted, beside Walking Ballista,
/// Treasure Vault, Mox Opal and Sol Ring in the library.
fn chapter_three_offers(revision: u16) -> (Vec<ObjectId>, [ObjectId; 4]) {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: revision,
            ..baylee_core::preset::HouseRules::default()
        })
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
        options, prompt, ..
    } = engine.pending().clone()
    else {
        unreachable!("chapter III searches the library")
    };
    assert_eq!(prompt, ChoicePrompt::SearchLibrary);
    (sorted(options), [ballista, vault, opal, ring])
}
