//! Spinal Embrace: a creature borrowed until the end step, then turned into life.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4cf3fb65-9107-428a-8853-029ec97112b5")
}

/// "Cast this spell only during combat. Untap target creature you don't control and gain control of
/// it. It gains haste until end of turn. At the beginning of the next end step, sacrifice it. If you
/// do, you gain life equal to its toughness."
#[test]
fn it_takes_the_creature_and_pays_out_its_toughness() {
    let giant = index::HILL_GIANT;
    let mut e = kit::game_now(SEED, &[], &[giant], &[card()], &[]);
    let taken = kit::obj(&e, P1, giant);
    let mana = [(ManaColor::Blue, 5), (ManaColor::Black, 1)];
    kit::float(&mut e, P0, &mana);
    assert!(!kit::castable(&e, P0, card()), "not outside combat");

    kit::to_step(&mut e, P0, Step::CombatBegin);
    e.dev_state_mut(P0).unwrap().set_tapped(taken, true);
    kit::float(&mut e, P0, &mana);
    kit::cast_at(&mut e, P0, card(), &[taken], &[]);
    assert_eq!(e.state().object(taken).unwrap().controller, P0);
    assert!(!kit::tapped(&e, taken));
    assert!(keywords(&e, taken).contains(KeywordSet::HASTE));

    kit::to_step(&mut e, P0, Step::End);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, taken), Zone::Graveyard);
    assert_eq!(kit::life(&e, P0), 23);
}

/// Without the sacrifice there is no life.
#[test]
fn a_creature_that_left_pays_nothing() {
    let (giant, unsummon) = (index::HILL_GIANT, index::UNSUMMON);
    let mut e = kit::game_now(SEED, &[], &[giant], &[card(), unsummon], &[]);
    let taken = kit::obj(&e, P1, giant);
    kit::to_step(&mut e, P0, Step::CombatBegin);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 6), (ManaColor::Black, 1)]);
    kit::cast_at(&mut e, P0, card(), &[taken], &[]);
    kit::cast_at(&mut e, P0, unsummon, &[taken], &[]);
    kit::to_step(&mut e, P0, Step::End);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, taken), Zone::Hand);
    assert_eq!(kit::life(&e, P0), 20);
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
