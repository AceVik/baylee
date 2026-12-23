//! Creepy Doll: a won coin flip destroys the creature it dealt combat damage
//! to.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f9c8f9e1-a3a8-47f7-8d29-f954d14ad37b")
}

/// "Whenever this creature deals combat damage to a creature, flip a coin. If
/// you win the flip, destroy that creature."
#[test]
fn a_won_flip_destroys_the_creature_it_scratched() {
    let mut seen = [false; 2];
    for seed in 0..48 {
        let mut e = kit::game_now(seed, &[card()], &[index::HILL_GIANT], &[], &[]);
        let doll = kit::obj(&e, P0, card());
        let giant = kit::obj(&e, P1, index::HILL_GIANT);
        kit::attack(&mut e, &[doll]);
        kit::block(&mut e, &[(giant, doll)]);
        kit::through_combat(&mut e);
        let flip = e
            .state()
            .journal
            .entries()
            .iter()
            .find_map(|entry| match entry.event {
                GameEvent::CoinFlipped { won, .. } => Some(won),
                _ => None,
            });
        let won = flip.expect("one point of damage flips a coin");
        let zone = if won {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        assert_eq!(kit::zone_of(&e, giant), zone);
        assert_eq!(
            kit::zone_of(&e, doll),
            Zone::Battlefield,
            "it is indestructible"
        );
        seen[usize::from(won)] = true;
        if seen == [true; 2] {
            return;
        }
    }
    panic!("both results were expected among the seeds: {seen:?}");
}
