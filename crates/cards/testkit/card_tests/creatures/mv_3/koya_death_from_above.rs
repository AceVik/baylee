//! Koya: takes a creature for the turn, or for good.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const KOYA: CardIndex = index::KOYA_DEATH_FROM_ABOVE;
const BEARS: CardIndex = index::GRIZZLY_BEARS;

/// "Exile up to one other target creature. At the beginning of the next end
/// step, you may pay {3}{B}. If you don't, return that card to the battlefield
/// under its owner's control."
#[test]
fn four_mana_at_the_end_step_keep_it_away() {
    for pays in [true, false] {
        let mut e = kit::game_now(SEED, &[], &[BEARS], &[KOYA], &[]);
        let bears = kit::obj(&e, P1, BEARS);
        kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
        e.apply(
            P0,
            PlayerAction::CastSpell {
                card: in_hand(&e, P0, KOYA).unwrap(),
            },
        )
        .unwrap();
        assert_eq!(pass_until_targets(&mut e, P0), vec![bears]);
        kit::aim(&mut e, &[bears], &[]);
        kit::settle(&mut e);
        assert_eq!(kit::zone_of(&e, bears), Zone::Exile);
        kit::to_step(&mut e, P0, Step::End);
        kit::float(&mut e, P0, &[(ManaColor::Black, 4)]);
        assert_eq!(kit::until_asked(&mut e), P0);
        kit::yes_no(&mut e, pays);
        pass_until(&mut e, stack_is_empty);
        assert_eq!(kit::zone_of(&e, bears) == Zone::Exile, pays);
        if !pays {
            assert_eq!(kit::obj(&e, P1, BEARS), bears);
        }
        assert_eq!(kit::pool_total(&e, P0), if pays { 0 } else { 4 });
    }
}
