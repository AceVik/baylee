//! Confiscation Coup: energy first, then the choice to spend its price.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c246cdb4-2fd8-487e-944e-3e52fbd1bbaa")
}
use baylee_card_testkit::card_tests::aura_kit as ak;

fn energy(e: &Engine<RegistryLookup>, seat: PlayerId) -> u32 {
    u32::from(e.state().players[usize::from(seat.get())].energy)
}

/// Casts the Coup at the opponent's `victim`; `pay` is the answer when P0 is
/// asked. Returns whether P0 was asked, who controls it and P0's energy.
fn coup(victim: CardIndex, pay: bool) -> (bool, PlayerId, u32) {
    let mut e = kit::game_now(SEED, &[], &[victim], &[card()], &[]);
    let victim = kit::obj(&e, P1, victim);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[victim], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::YesNo { .. }) || stack_is_empty(e)
    });
    let asked = matches!(e.pending(), Pending::YesNo { player: P0, .. });
    if asked {
        assert_eq!(energy(&e, P0), 4, "the energy is there to pay with");
        kit::yes_no(&mut e, pay);
        kit::settle(&mut e);
    }
    kit::next_main(&mut e, P0);
    (asked, ak::controller_of(&e, victim), energy(&e, P0))
}

#[test]
fn its_mana_value_in_energy_buys_it_for_good() {
    assert_eq!(coup(index::HILL_GIANT, true), (true, P0, 0));
    assert_eq!(coup(sol_ring(), true), (true, P0, 3));
    assert_eq!(coup(sol_ring(), false), (true, P1, 4), "you may pay");
    assert_eq!(
        coup(serra_angel(), true),
        (false, P1, 4),
        "five is too much"
    );
}
