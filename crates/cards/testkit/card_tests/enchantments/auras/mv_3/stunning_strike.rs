//! Stunning Strike — {2}{U} — Enchantment — Aura
//! It ends an attack, and holds down whoever is not legendary.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("139574fd-c61b-4615-9200-59f2c65f5703")
}

/// "When this Aura enters, tap enchanted creature and remove it from combat. As
/// long as enchanted creature isn't legendary, it doesn't untap during its
/// controller's untap step." Cast with flash after blocks.
#[test]
fn it_takes_an_attacker_out_of_combat_and_only_a_legend_untaps() {
    for (creature, stays_tapped) in [
        (index::GRIZZLY_BEARS, true),
        (index::ISAMARU_HOUND_OF_KONDA, false),
    ] {
        let mut e = kit::game_now(SEED, &[], &[creature], &[card()], &[]);
        let (theirs, before) = (kit::obj(&e, P1, creature), kit::life(&e, P0));
        kit::next_main(&mut e, P1);
        kit::attack(&mut e, &[theirs]);
        kit::block(&mut e, &[]);
        kit::pass_once(&mut e);
        let mana = [(ManaColor::Blue, 1), (ManaColor::Colorless, 2)];
        kit::float(&mut e, P0, &mana);
        kit::cast_at(&mut e, P0, card(), &[theirs], &[]);
        assert!(kit::tapped(&e, theirs));
        kit::next_main(&mut e, P0);
        assert_eq!(kit::life(&e, P0), before, "it was out of combat");
        kit::next_main(&mut e, P1);
        assert_eq!(kit::tapped(&e, theirs), stays_tapped);
    }
}

/// "When this Aura enters, tap enchanted creature": a creature at home is
/// tapped as well.
#[test]
fn it_taps_a_creature_that_is_not_fighting() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[], &[bears], &[card()], &[]);
    let theirs = kit::obj(&e, P1, bears);
    let mana = [(ManaColor::Blue, 1), (ManaColor::Colorless, 2)];
    kit::float(&mut e, P0, &mana);
    kit::cast_at(&mut e, P0, card(), &[theirs], &[]);
    assert!(kit::tapped(&e, theirs));
}
