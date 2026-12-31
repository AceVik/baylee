use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use baylee_engine::event::GameEvent;
use legends_kit::{self as lk, P0};

#[test]
fn one_shuffle_per_owner_after_both_creatures_move() {
    let card = card_index("2313eef6-5414-462c-bf2f-f3283786735f");
    for (revision, shuffles) in [(8, 2), (RULES_REVISION, 1)] {
        let mut e = lk::game_at(revision, SEED, &[card, index::GRIZZLY_BEARS], &[], &[], &[]);
        let stalker = lk::obj(&e, P0, card);
        let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let since = e.state().journal.len();
        lk::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
        lk::use_ability(&mut e, P0, card, 0, &[bear], &[]);
        assert_eq!(lk::zone_of(&e, stalker), Zone::Library);
        assert_eq!(lk::zone_of(&e, bear), Zone::Library);
        assert_eq!(
            e.state().journal.entries()[since..]
                .iter()
                .filter(|entry| matches!(entry.event, GameEvent::Shuffled { player: P0, .. }))
                .count(),
            shuffles
        );
    }
}
