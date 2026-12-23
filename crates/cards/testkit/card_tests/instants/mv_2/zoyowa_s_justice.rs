//! Zoyowa's Justice: the owner shuffles their permanent away and discovers
//! its mana value.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("17e11f0c-4ac7-4060-9e0b-27cd5c151e50")
}
use baylee_card_testkit::card_tests::partials_w1b_kit as wk;

/// "The owner of target artifact or creature with mana value 1 or greater
/// shuffles it into their library. Then that player discovers X, where X is
/// its mana value." Their library holds lands, one Grizzly Bears and one Craw
/// Wurm: their Hill Giant (four) finds the Bears or itself, never the Wurm.
#[test]
fn its_owner_discovers_the_mana_value_it_had() {
    let (giant, bears) = (index::HILL_GIANT, index::GRIZZLY_BEARS);
    let wurm = index::CRAW_WURM;
    let theirs = [giant, index::MEMNITE];
    let mut e = kit::game_now(SEED, &[], &theirs, &[card()], &[bears, wurm]);
    wk::replace_library(&mut e, P1, &[bears, wurm]);
    let target = kit::obj(&e, P1, giant);
    let mana = [(ManaColor::Red, 2)];
    kit::float(&mut e, P0, &mana);
    cast_with_floating(&mut e, P0, card());
    assert_eq!(
        aim_at(&mut e, P0, target),
        [target],
        "Memnite is worth nothing"
    );
    pass_until(&mut e, |e| !matches!(e.pending(), Pending::Priority { .. }));
    assert_eq!(e.pending().asked(), Some(P1), "the owner decides");
    let library = library_size(&e, P1);
    assert!(library < 3, "a card has been found");
    kit::drive(&mut e, &[], true, 0);
    kit::settle(&mut e);
    let found = [giant, bears].map(|c| on_battlefield(&e, P1, c).is_some());
    assert_ne!(found[0], found[1], "one of the two was cast for nothing");
    assert_eq!(library_size(&e, P1), 2);
    assert!(
        on_battlefield(&e, P1, wurm).is_none(),
        "six is more than four"
    );
}
