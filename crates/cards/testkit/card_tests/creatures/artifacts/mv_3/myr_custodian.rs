//! Myr Custodian: I look twice as deep as each opponent who wants to look.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("43923f24-7e95-4934-9a5c-8d9a5e06ddea")
}
use baylee_card_testkit::card_tests::partials_w1b_kit as wk;

/// "Scry 2. Then each opponent may scry 1." I put both cards away; the
/// opponent, asked after that, puts one away or does not look.
#[test]
fn i_scry_two_and_the_opponent_may_scry_one() {
    for looks in [true, false] {
        let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
        let mine = kit::top_of(&e, P0, 2);
        let theirs = kit::top_of(&e, P1, 1);
        kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
        cast_with_floating(&mut e, P0, card());
        let mut seen = vec![];
        wk::drive(
            &mut e,
            |e| {
                on_battlefield(e, P0, card()).is_some()
                    && stack_is_empty(e)
                    && matches!(e.pending(), Pending::Priority { .. })
            },
            |_, pending| match pending {
                Pending::Arrange { player, cards, .. } => {
                    seen.push((*player, cards.clone()));
                    Some(look_answer(cards, cards))
                }
                Pending::YesNo { player, .. } => {
                    assert_eq!(*player, P1, "my own scry is no question");
                    assert_eq!(seen.len(), 1, "then");
                    Some(PlayerAction::YesNo(looks))
                }
                _ => None,
            },
        );
        let mut wanted = vec![(P0, mine.clone())];
        if looks {
            wanted.push((P1, theirs.clone()));
        }
        assert_eq!(seen, wanted);
        assert!(!mine.contains(&kit::top_of(&e, P0, 1)[0]));
        assert_eq!(kit::top_of(&e, P1, 1) == theirs, !looks);
    }
}
