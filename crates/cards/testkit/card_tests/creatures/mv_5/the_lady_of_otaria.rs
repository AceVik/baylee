//! All four cards are revealed, even when none is a Dwarf.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::preset::RULES_REVISION;
use baylee_engine::event::GameEvent;

#[test]
fn the_lady_of_otaria_reveals_all_four() {
    let lady = card_index("1ea4f882-6872-4d9e-9532-5ba2bf848d00");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[lady, forest()], &[], &[], &[]);
        let land = lk::obj(&e, lk::P0, forest());
        kill(&mut e, land);
        let lib = ZoneLocation::Library(lk::P0);
        let top: Vec<_> = e
            .state()
            .zones
            .list(lib)
            .iter()
            .rev()
            .take(4)
            .copied()
            .collect();
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. }) || e.state().turn.active == lk::P1
        });
        if matches!(e.pending(), Pending::ChooseCards { .. }) {
            lk::choose(&mut e, &[]);
            lk::settle(&mut e);
        }
        let revealed = e
            .journal()
            .entries()
            .iter()
            .any(|entry| matches!(&entry.event,GameEvent::Revealed {cards,..} if *cards==top));
        assert_eq!(revealed, revision >= 9);
        assert!(
            top.iter()
                .all(|id| e.state().zones.list(lib)[..4].contains(id))
        );
    }
}
