#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_exile_links_a_nonland_from_each_opponent() {
    use baylee_engine::object::Rider;
    let card = index::KRANG_SHREDDER;
    let p2 = PlayerId::new(2);
    for revision in [8, RULES_REVISION] {
        let mut e = Duel::table(SEED, forest(), 3)
            .at_revision(revision)
            .hand(0, &[card])
            .hand(1, &[index::GRIZZLY_BEARS])
            .hand(2, &[index::HILL_GIANT])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let bear = lk::put_on_top(&mut e, P1, index::GRIZZLY_BEARS);
        let giant = lk::put_on_top(&mut e, p2, index::HILL_GIANT);
        lk::float(&mut e, P0, &[(ManaColor::Black, 6)]);
        lk::cast_at(&mut e, P0, card, &[], &[]);
        let host = lk::obj(&e, P0, card);
        for id in [bear, giant] {
            let o = e.state().object(id).unwrap();
            assert_eq!(
                o.riders
                    .iter()
                    .any(|r| matches!(r,Rider::LinkedExile{source,..} if source.object==host)),
                revision >= 9
            );
            if revision >= 9 {
                assert_eq!(o.zone, Zone::Exile);
            }
        }
    }
}
