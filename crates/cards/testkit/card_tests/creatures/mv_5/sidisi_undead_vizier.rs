#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn exploiting_then_accepting_the_unrestricted_search_requires_a_find() {
    let card = card_index("3406db41-6b95-48fc-b58e-4476220fd34d");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[index::GRIZZLY_BEARS], &[], &[card], &[]);
        let victim = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::Black, 5)]);
        lk::cast_until_asked(&mut e, P0, card);
        lk::choose(&mut e, &[victim]);
        lk::go_on(&mut e);
        lk::may(&mut e, P0, true);
        let Pending::ChooseCards { min, options, .. } = e.pending() else {
            panic!("{:?}", e.pending())
        };
        assert_eq!(*min, u8::from(revision >= 9));
        let found = options[0];
        lk::choose(&mut e, &[found]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, found), Zone::Hand);
    }
}
