//! Frontier Siege: mana in each main phase, or a fight for each flyer.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4cfaa5cf-cc3d-49a7-9544-38a8bb7e9ec1")
}

/// Casts the enchantment and takes this side.
fn besieged(mode: usize, theirs: &[CardIndex], hand: &[CardIndex]) -> Engine<RegistryLookup> {
    let mut e = kit::game_now(SEED, &[], theirs, &[&[card()], hand].concat(), &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, P0, card());
    kit::pick_mode(&mut e, mode);
    kit::settle(&mut e);
    e
}

/// "Khans — At the beginning of each of your main phases, add {G}{G}." The one
/// after combat too, and none in an opponent's.
#[test]
fn khans_bring_mana_in_each_of_your_main_phases() {
    let mut e = besieged(0, &[], &[]);
    kit::through_combat(&mut e);
    kit::settle(&mut e);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Green), 2);
    kit::next_main(&mut e, P1);
    kit::settle(&mut e);
    assert_eq!([P0, P1].map(|p| kit::pool_total(&e, p)), [0, 0]);
    kit::next_main(&mut e, P0);
    kit::settle(&mut e);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Green), 2);
}

/// "Dragons — Whenever a creature you control with flying enters, you may have
/// it fight target creature you don't control."
#[test]
fn dragons_let_a_flyer_fight_as_it_enters() {
    for fights in [true, false] {
        let (giant, angel, ogre) = (index::HILL_GIANT, index::SERRA_ANGEL, index::GRAY_OGRE);
        let mut e = besieged(1, &[giant], &[angel, ogre]);
        let foe = kit::obj(&e, P1, giant);
        kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
        kit::cast_at(&mut e, P0, ogre, &[], &[]);
        assert_eq!(kit::damage_on(&e, foe), 0, "it doesn't fly");
        kit::float(&mut e, P0, &[(ManaColor::White, 5)]);
        cast_with_floating(&mut e, P0, angel);
        assert_eq!(pass_until_targets(&mut e, P0), [foe]);
        kit::aim(&mut e, &[foe], &[]);
        pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
        kit::yes_no(&mut e, fights);
        kit::settle(&mut e);
        assert_eq!(kit::zone_of(&e, foe) == Zone::Graveyard, fights);
        assert_eq!(
            kit::damage_on(&e, kit::obj(&e, P0, angel)),
            if fights { 3 } else { 0 }
        );
    }
}
