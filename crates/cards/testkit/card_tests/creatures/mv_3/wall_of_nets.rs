//! Wall of Nets: what it blocks hangs in the nets until the wall is gone.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("cd112962-b297-403c-bede-c8b587f379b3")
}

/// "At end of combat, exile all creatures blocked by this creature. When this creature leaves the
/// battlefield, return all cards exiled with it to the battlefield under their owners' control."
#[test]
fn the_blocked_attacker_is_exiled_and_comes_back_with_the_walls_departure() {
    let (bears, giant, unsummon) = (index::GRIZZLY_BEARS, index::HILL_GIANT, index::UNSUMMON);
    let mut e = kit::game_now(SEED, &[bears, giant], &[card()], &[unsummon], &[]);
    let [bear, giant] = [bears, giant].map(|c| kit::obj(&e, P0, c));
    let wall = kit::obj(&e, P1, card());
    kit::attack(&mut e, &[bear, giant]);
    kit::block(&mut e, &[(wall, bear)]);
    kit::through_combat(&mut e);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bear), Zone::Exile);
    assert_eq!(kit::zone_of(&e, giant), Zone::Battlefield);

    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    kit::cast_at(&mut e, P0, unsummon, &[wall], &[]);
    assert_eq!(kit::zone_of(&e, wall), Zone::Hand);
    assert!(
        on_battlefield(&e, P0, bears).is_some(),
        "under its owner's control"
    );
}

/// Until rules revision 5 nothing hung in the nets (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_lets_the_attacker_go() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_at(5, SEED, &[bears], &[card()], &[], &[]);
    let [bear, wall] = [(P0, bears), (P1, card())].map(|(seat, c)| kit::obj(&e, seat, c));
    kit::attack(&mut e, &[bear]);
    kit::block(&mut e, &[(wall, bear)]);
    kit::through_combat(&mut e);
    assert_eq!(kit::zone_of(&e, bear), Zone::Battlefield);
}
