//! Even the cards Torsten leaves behind are revealed.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::preset::RULES_REVISION;
use baylee_engine::event::GameEvent;

#[test]
fn torsten_reveals_all_seven_before_the_choice() {
    let torsten = card_index("3b1c6c1e-e298-4f45-8ab7-e0bb5358e11f");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[], &[], &[torsten], &[]);
        lk::float(
            &mut e,
            lk::P0,
            &[(ManaColor::Green, 6), (ManaColor::White, 1)],
        );
        lk::cast_until_asked(&mut e, lk::P0, torsten);
        let Pending::ChooseCards {
            options, min: 0, ..
        } = e.pending()
        else {
            panic!("{:?}", e.pending())
        };
        assert_eq!(options.len(), 7);
        let revealed=e.journal().entries().iter().any(|entry|matches!(&entry.event,
            GameEvent::Revealed {cards,..} if cards.len()==7 && options.iter().all(|id|cards.contains(id))));
        assert_eq!(revealed, revision >= 9);
        lk::choose(&mut e, &[]);
        lk::settle(&mut e);
        assert_eq!(lk::cards_in_hand(&e, lk::P0), 0);
    }
}
