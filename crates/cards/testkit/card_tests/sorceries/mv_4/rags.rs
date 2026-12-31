#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn riches_changes_control_after_the_last_choice() {
    for (revision, controller) in [(8, P0), (RULES_REVISION, P1)] {
        let last = PlayerId::new(2);
        let mut e = Duel::table(SEED, forest(), 3)
            .at_revision(revision)
            .battlefield(1, &[index::GRIZZLY_BEARS])
            .battlefield(2, &[index::HILL_GIANT])
            .hand(0, &[index::RAGS])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        let giant = lk::obj(&e, last, index::HILL_GIANT);
        let card = hand_to_graveyard(&mut e, P0, index::RAGS);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 7)]);
        e.apply(P0, PlayerAction::CastSpell { card }).unwrap();
        assert_eq!(lk::card_choice(&mut e).0, P1);
        lk::choose(&mut e, &[bear]);
        assert_eq!(lk::card_choice(&mut e).0, last);
        assert_eq!(e.state().object(bear).unwrap().controller, controller);
        let held = e.held_choices();
        if revision < 9 {
            assert!(held.is_empty());
        } else {
            assert_eq!(held.len(), 1);
            assert_eq!(held[0].object, Some(bear));
            assert_eq!(
                held[0].action,
                baylee_engine::event::ChosenAction::ChangeControl
            );
        }
        lk::choose(&mut e, &[giant]);
        lk::settle(&mut e);
        assert_eq!(lk::obj(&e, P0, index::GRIZZLY_BEARS), bear);
        assert_eq!(lk::obj(&e, P0, index::HILL_GIANT), giant);
    }
}
