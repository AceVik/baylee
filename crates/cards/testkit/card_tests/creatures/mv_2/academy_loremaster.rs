//! Academy Loremaster — {U}{U} — Creature — Human Wizard (2/3)
//! A card more, and every spell of the turn two dearer.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7d540860-ae94-4773-a526-aaffca3eb057")
}

/// "At the beginning of each player's draw step, that player may draw an
/// additional card. If they do, spells they cast this turn cost {2} more to
/// cast." The other player's spells cost what they did.
#[test]
fn whoever_draws_the_card_pays_two_more_all_turn() {
    let (memnite, bolt) = (index::MEMNITE, index::LIGHTNING_BOLT);
    for more in [true, false] {
        let hand = [card(), bolt];
        let mut e = kit::game_now(SEED, &[], &[], &hand, &[memnite]);
        kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
        kit::cast_at(&mut e, P0, card(), &[], &[]);
        assert_eq!(kit::until_asked(&mut e), P1);
        assert_eq!(e.state().turn.step, Step::Draw);
        let held = kit::cards_in_hand(&e, P1);
        kit::yes_no(&mut e, more);
        pass_until(&mut e, |e| {
            e.state().turn.phase == Phase::FirstMain && stack_is_empty(e)
        });
        assert_eq!(kit::cards_in_hand(&e, P1), held + usize::from(more));
        assert_eq!(kit::castable(&e, P1, memnite), !more);
        kit::float(&mut e, P1, &[(ManaColor::Colorless, 2)]);
        assert!(kit::castable(&e, P1, memnite));
        kit::pass_once(&mut e);
        kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        assert!(kit::castable(&e, P0, bolt));
    }
}
