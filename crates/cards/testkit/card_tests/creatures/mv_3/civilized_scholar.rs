use super::*;
use baylee_engine::event::GameEvent;
use legends_kit::{self as lk, P0};

#[test]
fn discarding_a_creature_untaps_the_scholar_before_transforming() {
    let card = card_index("8662c9be-2244-4ea3-bf80-31a117f40a59");
    for revision in [8, baylee_core::preset::RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card],
            &[],
            &[baylee_core::generated::index::MEMNITE],
            &[],
        );
        let id = lk::obj(&e, P0, card);
        let discard = in_hand(&e, P0, baylee_core::generated::index::MEMNITE).unwrap();
        let start = e.state().journal.len();
        activate(&mut e, P0, card, 0);
        lk::card_choice(&mut e);
        lk::choose(&mut e, &[discard]);
        lk::settle(&mut e);
        let events = &e.state().journal.entries()[start..];
        let untap = events
            .iter()
            .position(
                |entry| matches!(entry.event,GameEvent::ObjectUntapped{object,..} if object==id),
            )
            .unwrap();
        let turn = events
            .iter()
            .position(|entry| matches!(entry.event,GameEvent::Transformed{object,..} if object==id))
            .unwrap();
        // The face change is deferred even at revision 8.
        assert!(untap < turn);
        assert_eq!(pt(&e, id), (5, 1));
    }
}
