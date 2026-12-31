#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn name_a_card_before_the_random_reveal() {
    for revision in [8, RULES_REVISION] {
        let card = index::DEMENTIA_SLIVER;
        let mut e = lk::game_at(revision, SEED, &[card], &[], &[], &[forest()]);
        let sliver = lk::obj(&e, P0, card);
        let target = in_hand(&e, P1, forest()).unwrap();
        let slot = priority_offer(&e)
            .abilities
            .iter()
            .find(|(id, _)| *id == sliver)
            .unwrap()
            .1;
        activate(&mut e, P0, card, slot);
        if matches!(e.pending(), Pending::ChoosePlayer { .. }) {
            lk::aim_player(&mut e, P1);
        } else {
            lk::aim(&mut e, &[], &[P1]);
        }
        lk::go_on(&mut e);
        if revision >= 9 {
            assert!(matches!(
                e.pending(),
                Pending::ChooseCardName { player: P0, .. }
            ));
            e.apply(
                P0,
                PlayerAction::ChooseCardName {
                    card: forest(),
                    face: 0,
                },
            )
            .unwrap();
            lk::settle(&mut e);
        }
        assert_eq!(
            lk::zone_of(&e, target),
            if revision >= 9 {
                Zone::Graveyard
            } else {
                Zone::Hand
            }
        );
    }
}
