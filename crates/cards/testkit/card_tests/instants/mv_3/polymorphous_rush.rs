//! Polymorphous Rush: your small creatures become a big one for a turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3098626a-b786-4f54-83df-51833729c1ec")
}

/// Two targets cost five mana; they become the opponent's Serra Angel, chosen
/// only as the spell resolves, the third creature does not.
#[test]
fn each_target_is_the_chosen_creature_until_end_of_turn() {
    let ours = [index::GRIZZLY_BEARS, index::SAVANNAH_LIONS, index::SQUIRE];
    let mut e = kit::game_now(SEED, &ours, &[serra_angel()], &[card()], &[]);
    let [bears, lions, squire] = ours.map(|c| kit::obj(&e, P0, c));
    let angel = kit::obj(&e, P1, serra_angel());
    kit::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { options, min, .. } = e.pending().clone() else {
        panic!("targets are chosen: {:?}", e.pending())
    };
    assert_eq!(min, 0, "any number");
    assert!(!options.contains(&angel), "you control");
    kit::aim(&mut e, &[bears, lions], &[]);
    assert_eq!(kit::pool_total(&e, P0), 0, "three for one, two for another");
    let (player, offer) = kit::card_choice(&mut e);
    assert_eq!((player, offer.len()), (P0, 4), "any creature");
    kit::choose(&mut e, &[angel]);
    kit::settle(&mut e);

    for id in [bears, lions] {
        assert_eq!(pt(&e, id), (4, 4));
        assert!(keywords(&e, id).contains(KeywordSet::FLYING));
    }
    assert_eq!(pt(&e, squire), (1, 2));
    kit::next_main(&mut e, P0);
    assert_eq!([pt(&e, bears), pt(&e, lions)], [(2, 2), (2, 1)]);
    assert!(!keywords(&e, bears).contains(KeywordSet::FLYING));
}
