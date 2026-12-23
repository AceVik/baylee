//! Retribution — {2}{R}{R} — Sorcery
//! The opponent gives one up, and the other does not come away whole.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("2c7b0034-7eb5-4950-b6dc-8e1d07d26899")
}

/// "Choose two target creatures controlled by the same opponent. That player
/// chooses and sacrifices one of those creatures. Put a -1/-1 counter on the
/// other." The first target is the one given up.
#[test]
fn the_opponent_chooses_and_the_other_shrinks() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[], &[bears, giant], &[card()], &[]);
    let [bears, giant] = [bears, giant].map(|c| kit::obj(&e, P1, c));
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[bears, giant], &[]);
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!((player, options.len()), (P1, 2));
    kit::choose(&mut e, &[bears]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(counters_on(&e, giant, CounterKind::M1M1), 1);
    assert_eq!(pt(&e, giant), (2, 2));
}
