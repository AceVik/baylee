//! `cards/creatures/mv_3/akiri_fearless_voyager.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn akiri() -> CardIndex {
    card_index("c03ae426-2536-4c20-a73a-a24e816f76b0")
}

/// Akiri, Grizzly Bears wearing a Bonesplitter, and Savannah Lions wearing
/// nothing, at our first main phase.
fn equipped_bears() -> (Engine<RegistryLookup>, ObjectId, ObjectId, ObjectId) {
    let mut e = lk::game(
        SEED,
        &[
            akiri(),
            index::GRIZZLY_BEARS,
            index::SAVANNAH_LIONS,
            index::BONESPLITTER,
        ],
        &[],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);
    let blade = lk::obj(&e, lk::P0, index::BONESPLITTER);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    activate(&mut e, lk::P0, index::BONESPLITTER, 0);
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);
    assert_eq!(
        e.state().object(blade).and_then(|o| o.attached_to),
        Some(bears)
    );
    (e, bears, lions, blade)
}

fn hand_size(e: &Engine<RegistryLookup>) -> usize {
    e.state().zones.list(ZoneLocation::Hand(lk::P0)).len()
}

/// "Whenever you attack a player with one or more equipped creatures, draw
/// a card." Once for the player, however many equipped creatures; not for
/// an attack with no equipped creature.
#[test]
fn akiri_draws_when_you_attack_a_player_with_an_equipped_creature() {
    let (mut e, _bears, lions, _blade) = equipped_bears();
    let before = hand_size(&e);
    lk::attack(&mut e, &[lions]);
    assert_eq!(hand_size(&e), before, "no equipped creature attacked");

    let (mut e, bears, lions, _blade) = equipped_bears();
    let before = hand_size(&e);
    lk::attack(&mut e, &[bears, lions]);
    assert_eq!(
        hand_size(&e),
        before + 1,
        "one card for the one player attacked"
    );
}

/// "{W}: You may unattach an Equipment from a creature you control. If you
/// do, tap that creature and it gains indestructible until end of turn."
#[test]
fn akiri_unattaches_an_equipment_then_taps_and_shields_its_creature() {
    let (mut e, bears, lions, blade) = equipped_bears();
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    activate(&mut e, lk::P0, akiri(), 1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, min, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(
        options,
        vec![blade],
        "the one Equipment on a creature of ours"
    );
    assert_eq!(min, 0, "\"you may\"");
    lk::drive(&mut e, &[blade], true, 0);
    lk::settle(&mut e);
    assert_eq!(
        e.state().object(blade).and_then(|o| o.attached_to),
        None,
        "unattached"
    );
    assert_eq!(lk::zone_of(&e, blade), Zone::Battlefield);
    assert!(lk::tapped(&e, bears), "that creature is tapped");
    assert!(!lk::tapped(&e, lions), "and no other");
    assert_eq!(pt(&e, bears), (2, 2), "the Bonesplitter's bonus is gone");

    // Indestructible until end of turn: a Lightning Bolt does not destroy it.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[bears], &[]);
    assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield, "indestructible");
}

/// Choosing no Equipment does nothing: nothing taps, nothing comes off.
#[test]
fn akiri_unattaching_nothing_taps_nothing() {
    let (mut e, bears, _lions, blade) = equipped_bears();
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    activate(&mut e, lk::P0, akiri(), 1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    lk::drive(&mut e, &[], true, 0);
    lk::settle(&mut e);
    assert_eq!(
        e.state().object(blade).and_then(|o| o.attached_to),
        Some(bears)
    );
    assert!(!lk::tapped(&e, bears));
}
