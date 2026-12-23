//! Shadowheart, Dark Justiciar — {3}{B} — Legendary Creature — Human Elf Cleric (3/4)
//! A creature is worth its last power in cards.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("180919a5-67b2-473a-9b90-a828bdc2477c")
}

/// "{1}{B}, {T}, Sacrifice another creature: Draw X cards, where X is that
/// creature's power." The Giant died a 5/5; she can't feed herself.
#[test]
fn it_draws_the_power_the_creature_last_had() {
    let giant = index::HILL_GIANT;
    for (board, able) in [(vec![card()], false), (vec![card(), giant], true)] {
        let mut e = kit::game_now(SEED, &board, &[], &[], &[]);
        if able {
            let fodder = kit::obj(&e, P0, giant);
            kit::set_counters(&mut e, fodder, CounterKind::P1P1, 2);
        }
        let mana = [(ManaColor::Black, 1), (ManaColor::Colorless, 1)];
        kit::float(&mut e, P0, &mana);
        assert_eq!(kit::offered(&e, card(), P0, 0), able);
        if !able {
            continue;
        }
        let (fodder, held) = (kit::obj(&e, P0, giant), kit::cards_in_hand(&e, P0));
        activate(&mut e, P0, card(), 0);
        if matches!(e.pending(), Pending::ChooseCards { .. }) {
            kit::choose(&mut e, &[fodder]);
        }
        kit::settle(&mut e);
        assert_eq!(kit::zone_of(&e, fodder), Zone::Graveyard);
        assert_eq!(kit::cards_in_hand(&e, P0), held + 5);
        assert!(kit::tapped(&e, kit::obj(&e, P0, card())));
    }
}
