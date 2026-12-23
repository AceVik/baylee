//! Granted mana abilities that cost more than the tap, played on a board. The
//! projection leaves them out (`baylee_cards_dsl::tap_only`), and
//! `ai_coverage_guards::priced_grants` names each of them.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::generated::subtypes::artifact;
use lk::P0;

/// Uses the `nth` granted ability of `source` for blue mana.
#[track_caller]
fn make_blue(e: &mut Engine<RegistryLookup>, source: ObjectId, nth: u32) {
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source,
            ability_index: baylee_engine::choice::granted_ability(nth),
        },
    )
    .unwrap();
    e.apply(P0, PlayerAction::ChooseColor(ManaColor::Blue))
        .unwrap();
    assert_eq!(lk::pool_of(e, P0, ManaColor::Blue), 1);
    assert!(stack_is_empty(e), "a mana ability does not use the stack");
}

/// Lithoform Blight (ZNR #110): "Enchanted land loses all land types and
/// abilities and has "{T}: Add {C}" and "{T}, Pay 1 life: Add one mana of any
/// color.""
#[test]
fn lithoform_blight_makes_any_color_for_a_life() {
    let card = index::LITHOFORM_BLIGHT;
    let mut e = lk::game_now(SEED, &[index::MOUNTAIN], &[], &[card], &[]);
    let land = lk::obj(&e, P0, index::MOUNTAIN);
    lk::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    lk::cast_at(&mut e, P0, card, &[land], &[]);
    let now = e.state().object(land).unwrap().characteristics();
    assert!(now.subtypes.is_empty(), "no Mountain any more");
    let before = lk::life(&e, P0);
    make_blue(&mut e, land, 1);
    assert_eq!(lk::life(&e, P0), before - 1);
    assert!(lk::tapped(&e, land));
}

/// Minimus Containment (AFR #24): "Enchanted permanent is a Treasure artifact
/// with "{T}, Sacrifice this artifact: Add one mana of any color," and it loses
/// all other abilities."
#[test]
fn minimus_containment_makes_a_treasure_of_a_creature() {
    let (card, elves) = (index::MINIMUS_CONTAINMENT, index::LLANOWAR_ELVES);
    let mut e = lk::game_now(SEED, &[elves], &[], &[card], &[]);
    let host = lk::obj(&e, P0, elves);
    lk::float(&mut e, P0, &[(ManaColor::White, 3)]);
    lk::cast_at(&mut e, P0, card, &[host], &[]);
    becomes_treasure_and_pays(&mut e, host);
}

/// Vraska, Betrayal's Sting (ONE #115): "−2: Target creature becomes a Treasure
/// artifact with "{T}, Sacrifice this artifact: Add one mana of any color" and
/// loses all other card types and abilities."
#[test]
fn vraska_makes_a_treasure_of_a_creature() {
    let (card, elves) = (index::VRASKA_BETRAYAL_S_STING, index::LLANOWAR_ELVES);
    let mut e = lk::game_now(SEED, &[card, elves], &[], &[], &[]);
    let vraska = lk::obj(&e, P0, card);
    let host = lk::obj(&e, P0, elves);
    lk::use_ability(&mut e, P0, card, 2, &[host], &[]);
    assert_eq!(counters_on(&e, vraska, CounterKind::Loyalty), 4);
    becomes_treasure_and_pays(&mut e, host);
}

/// `host` is a Treasure artifact and nothing else, and is sacrificed for one
/// mana.
#[track_caller]
fn becomes_treasure_and_pays(e: &mut Engine<RegistryLookup>, host: ObjectId) {
    let now = e.state().object(host).unwrap().characteristics();
    assert_eq!(now.types, TypeSet::ARTIFACT);
    assert!(now.subtypes.contains(artifact::TREASURE));
    make_blue(e, host, 0);
    assert_eq!(lk::zone_of(e, host), Zone::Graveyard);
}
