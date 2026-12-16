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

/// Akiri, a Rabbit Battery and a Bonesplitter at our first main phase.
/// `battery_on_bears` reconfigures the Battery onto Grizzly Bears (it stops
/// being a creature while attached, CR 702.151b); otherwise the Bonesplitter
/// goes onto the Battery, a creature that is also an Equipment.
fn with_a_rabbit_battery(
    battery_on_bears: bool,
) -> (Engine<RegistryLookup>, ObjectId, ObjectId, ObjectId) {
    let mut e = lk::game(
        SEED,
        &[
            akiri(),
            index::GRIZZLY_BEARS,
            index::RABBIT_BATTERY,
            index::BONESPLITTER,
        ],
        &[],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let battery = lk::obj(&e, lk::P0, index::RABBIT_BATTERY);
    let blade = lk::obj(&e, lk::P0, index::BONESPLITTER);
    if battery_on_bears {
        lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
        activate(&mut e, lk::P0, index::RABBIT_BATTERY, 2);
        lk::aim(&mut e, &[bears], &[]);
        lk::settle(&mut e);
        assert_eq!(
            e.state().object(battery).and_then(|o| o.attached_to),
            Some(bears)
        );
    } else {
        lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
        activate(&mut e, lk::P0, index::BONESPLITTER, 0);
        lk::aim(&mut e, &[battery], &[]);
        lk::settle(&mut e);
        assert_eq!(
            e.state().object(blade).and_then(|o| o.attached_to),
            Some(battery)
        );
    }
    (e, bears, battery, blade)
}

/// Akiri's {W} with the one Equipment `chosen`.
fn unattach(e: &mut Engine<RegistryLookup>, chosen: ObjectId) {
    lk::float(e, lk::P0, &[(ManaColor::White, 1)]);
    activate(e, lk::P0, akiri(), 1);
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseCards { .. }));
    lk::drive(e, &[chosen], true, 0);
    lk::settle(e);
}

/// "That creature" is the one the Equipment was on, whatever else it is: a
/// Rabbit Battery standing as a creature and wearing a Bonesplitter is
/// tapped and shielded when the Bonesplitter comes off it.
#[test]
fn akiri_taps_a_creature_that_is_also_an_equipment() {
    let (mut e, bears, battery, blade) = with_a_rabbit_battery(false);
    unattach(&mut e, blade);
    assert_eq!(
        e.state().object(blade).and_then(|o| o.attached_to),
        None,
        "the Bonesplitter came off"
    );
    assert!(lk::tapped(&e, battery), "the Battery it was on is tapped");
    assert!(!lk::tapped(&e, bears));
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[battery], &[]);
    assert_eq!(
        lk::zone_of(&e, battery),
        Zone::Battlefield,
        "and indestructible"
    );
}

/// And the Equipment is never "that creature": a Rabbit Battery taken off
/// the Bears is a creature again (CR 702.151b), and stays untapped and
/// destructible while the Bears are tapped and shielded.
#[test]
fn akiri_leaves_a_reconfigured_equipment_alone_when_it_comes_off() {
    let (mut e, bears, battery, _blade) = with_a_rabbit_battery(true);
    unattach(&mut e, battery);
    assert_eq!(
        e.state().object(battery).and_then(|o| o.attached_to),
        None,
        "the Battery came off"
    );
    assert!(lk::tapped(&e, bears), "the Bears it was on are tapped");
    assert!(!lk::tapped(&e, battery), "the Battery is not");
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[battery], &[]);
    assert_eq!(
        lk::zone_of(&e, battery),
        Zone::Graveyard,
        "the Battery gained nothing"
    );
}
