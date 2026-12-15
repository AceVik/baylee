//! `cards/creatures/mv_2/professor_hojo.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn professor_hojo() -> CardIndex {
    card_index("4ca66b33-28c2-4d0d-8a44-9d891ab13e18")
}

fn hand_size(e: &Engine<RegistryLookup>) -> usize {
    e.state().zones.list(ZoneLocation::Hand(lk::P0)).len()
}

/// "The first activated ability you activate during your turn that targets
/// a creature you control costs {2} less to activate." "Whenever one or
/// more creatures you control become the target of an activated ability,
/// draw a card. This ability triggers only once each turn."
///
/// Hammer of Nazahn's Equip {4} is the first: it costs {2} and draws.
/// Bonesplitter's Equip {1} after it costs {1} and draws nothing.
#[test]
fn professor_hojo_discounts_the_first_activation_at_your_creature_and_draws_once() {
    let mut e = lk::game(
        SEED,
        &[
            professor_hojo(),
            index::HAMMER_OF_NAZAHN,
            index::BONESPLITTER,
            index::GRIZZLY_BEARS,
        ],
        &[],
        &[],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let hammer = lk::obj(&e, lk::P0, index::HAMMER_OF_NAZAHN);
    let blade = lk::obj(&e, lk::P0, index::BONESPLITTER);
    let before = hand_size(&e);

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, lk::P0, index::HAMMER_OF_NAZAHN, 0);
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);
    assert_eq!(
        e.state().object(hammer).and_then(|o| o.attached_to),
        Some(bears),
        "Equip {{4}} was paid with {{2}}"
    );
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(hand_size(&e), before + 1, "the targeting drew a card");

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    activate(&mut e, lk::P0, index::BONESPLITTER, 0);
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);
    assert_eq!(
        e.state().object(blade).and_then(|o| o.attached_to),
        Some(bears)
    );
    assert_eq!(
        lk::pool_total(&e, lk::P0),
        0,
        "the second activation pays its full {{1}}"
    );
    assert_eq!(
        hand_size(&e),
        before + 1,
        "and the trigger fired only once this turn"
    );
}
