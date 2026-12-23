//! Narcolepsy: the enchanted creature is tapped in each upkeep.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3da1412e-a72c-4da1-8848-37145ca6614a")
}

/// "At the beginning of each upkeep, if enchanted creature is untapped, tap
/// it."
#[test]
fn the_enchanted_creature_is_tapped_right_after_it_untapped() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[], &[bears, bears], &[card()], &[]);
    let both = all_on_battlefield(&e, P1, bears);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    kit::cast_at(&mut e, P0, card(), &both[..1], &[]);
    assert!(!kit::tapped(&e, both[0]), "not before an upkeep");
    kit::to_step(&mut e, P1, baylee_engine::turn::Step::Draw);
    assert!(kit::tapped(&e, both[0]));
    assert_eq!(kit::attackers_offered(&mut e), both[1..]);
    kit::to_step(&mut e, P0, baylee_engine::turn::Step::Draw);
    assert!(kit::tapped(&e, both[0]) && !kit::tapped(&e, both[1]));
}
