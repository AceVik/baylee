#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_suspended_spell_returns_the_creatures_together() {
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[],
            &[index::LIVING_END, index::GRIZZLY_BEARS],
            &[index::CLONE],
        );
        let card = in_hand(&e, P0, index::LIVING_END).unwrap();
        hand_to_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
        hand_to_graveyard(&mut e, P1, index::CLONE);
        lk::float(&mut e, P0, &[(ManaColor::Black, 4)]);
        e.apply(P0, PlayerAction::Suspend { card }).unwrap();
        accept_free_cast(&mut e, P0);
        lk::go_on(&mut e);
        if revision == 8 {
            assert!(matches!(e.pending(),Pending::ChooseTargets{player,..} if *player==P1));
        } else {
            lk::settle(&mut e);
            assert!(on_battlefield(&e, P0, index::GRIZZLY_BEARS).is_some());
            assert!(in_graveyard(&e, P1, index::CLONE).is_some());
        }
    }
}
