//! Jeweled Amulet: one mana kept for later, of the type it was paid with.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::mana::ManaPool;
use kit::P0;

fn card() -> CardIndex {
    card_index("e2ad4b4d-d5fe-4a64-9b40-296c8fc8bcce")
}

/// "{1}, {T}: Put a charge counter on this artifact. Note the type of mana spent to pay this
/// activation cost. Activate only if there are no charge counters on this artifact. {T}, Remove a
/// charge counter from this artifact: Add one mana of this artifact's last noted type."
#[test]
fn it_gives_back_the_type_last_noted() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let amulet = kit::obj(&e, P0, card());
    let untap = |e: &mut Engine<RegistryLookup>| {
        e.dev_state_mut(P0).unwrap().set_tapped(amulet, false);
        e.refresh_offer();
    };
    for color in [ManaColor::Green, ManaColor::Red] {
        assert!(!kit::offered(&e, card(), P0, 1), "nothing is stored");
        kit::float(&mut e, P0, &[(color, 1)]);
        kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
        assert_eq!(kit::pool_total(&e, P0), 0);
        untap(&mut e);
        kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
        assert!(!kit::offered(&e, card(), P0, 0), "it holds a counter");

        activate(&mut e, P0, card(), 1);
        kit::settle(&mut e);
        assert_eq!(kit::pool_of(&e, P0, color), 1);
        assert_eq!(kit::pool_total(&e, P0), 2);
        e.dev_state_mut(P0).unwrap().players[0].mana_pool = ManaPool::new();
        untap(&mut e);
    }
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
