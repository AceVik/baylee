//! Curse of the Pierced Heart: one damage each upkeep, to the enchanted
//! player or to a planeswalker of theirs.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f22c3624-6bd5-4761-b8ad-ac301ad9351c")
}

/// "At the beginning of enchanted player's upkeep, this Aura deals 1 damage to
/// that player or a planeswalker that player controls."
#[test]
fn its_controller_picks_the_planeswalker_or_the_player() {
    let jace = index::JACE_BELEREN;
    let mut e = kit::game_now(SEED, &[jace], &[jace], &[card()], &[]);
    let theirs = kit::obj(&e, P1, jace);
    let loyalty = counters_on(&e, theirs, CounterKind::Loyalty);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    kit::announce(&mut e, P0, card(), 0, 0, &[], &[P1]);
    kit::settle(&mut e);

    assert_eq!(
        kit::card_choice(&mut e),
        (P0, vec![theirs]),
        "only that player's"
    );
    assert_eq!(e.state().turn.active, P1);
    kit::choose(&mut e, &[theirs]);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, theirs, CounterKind::Loyalty), loyalty - 1);
    assert_eq!(kit::life(&e, P1), 20);

    assert_eq!(kit::card_choice(&mut e), (P0, vec![theirs]));
    kit::choose(&mut e, &[]);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, theirs, CounterKind::Loyalty), loyalty - 1);
    assert_eq!((kit::life(&e, P1), kit::life(&e, P0)), (19, 20));
}
