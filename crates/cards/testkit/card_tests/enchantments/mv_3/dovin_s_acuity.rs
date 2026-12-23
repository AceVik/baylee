//! Dovin's Acuity: two life and a card, again after an instant in your main
//! phase.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("898e480d-c44e-4080-910a-f53e4ee471e1")
}

/// Casts Shock at P1 with P0.
fn shock(e: &mut Engine<RegistryLookup>) {
    kit::float(e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(e, P0, index::SHOCK);
    kit::aim(e, &[], &[P1]);
}

#[test]
fn an_instant_in_your_main_phase_may_return_it() {
    let hand = [card(), index::SHOCK, index::SHOCK];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let mana = [(ManaColor::White, 1), (ManaColor::Blue, 2)];
    kit::float(&mut e, P0, &mana);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(kit::life(&e, P0), 22);
    assert_eq!(kit::cards_in_hand(&e, P0), 3, "two Shocks and a new card");
    let acuity = kit::obj(&e, P0, card());
    shock(&mut e);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, false);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, acuity), Zone::Battlefield, "it may stay");
    shock(&mut e);
    kit::until_asked(&mut e);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, acuity), Zone::Hand);
    assert_eq!(kit::life(&e, P1), 16);
}

/// Neither during combat nor in the opponent's main phase, and a sorcery is no
/// instant.
#[test]
fn outside_your_main_phase_nothing_is_asked() {
    let hand = [index::SHOCK, index::SHOCK, index::DIVINATION];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    let acuity = kit::obj(&e, P0, card());
    let stays = |e: &mut Engine<RegistryLookup>, why: &str| {
        for _ in 0..2 {
            assert!(!matches!(e.pending(), Pending::YesNo { .. }), "{why}");
            kit::pass_once(e);
        }
        assert_eq!(kit::zone_of(e, acuity), Zone::Battlefield, "{why}");
    };
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P0, index::DIVINATION);
    stays(&mut e, "a sorcery");
    kit::to_step(&mut e, P0, Step::CombatBegin);
    shock(&mut e);
    stays(&mut e, "combat");
    reach_their_main_phase(&mut e, P1);
    kit::pass_once(&mut e);
    shock(&mut e);
    stays(&mut e, "the opponent's turn");
    assert_eq!(kit::life(&e, P1), 16, "both Shocks resolved");
}
