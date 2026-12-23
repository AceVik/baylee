//! Seal of the Guildpact: a spell of both colors costs two less.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9a2d60bc-3024-4a1b-ad74-81645fd227c4")
}

/// Green, then white: green is not offered again. The Bears cost {G}, Watchwolf
/// as much as its colors, the Giant what he prints.
#[test]
fn each_chosen_color_is_one_less() {
    let (bears, giant, both) = (
        index::GRIZZLY_BEARS,
        index::HILL_GIANT,
        index::ARMADILLO_CLOAK,
    );
    let hand = [card(), bears, giant, both];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    cast_with_floating(&mut e, P0, card());
    for color in [ManaColor::Green, ManaColor::White] {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseColor { .. })
        });
        let Pending::ChooseColor { options, .. } = e.pending().clone() else {
            unreachable!()
        };
        let again = color == ManaColor::White;
        assert_eq!(options.contains(&ManaColor::Green), !again);
        assert_eq!(options.len(), if again { 4 } else { 5 });
        e.apply(P0, PlayerAction::ChooseColor(color)).unwrap();
    }
    let own = kit::obj(&e, P0, card());
    assert_eq!(kit::zone_of(&e, own), Zone::Battlefield);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    assert!(kit::castable(&e, P0, bears), "{{1}}{{G}} is {{G}}");
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    assert!(!kit::castable(&e, P0, giant), "{{3}}{{R}} is no less");
    assert!(kit::castable(&e, P0, both), "{{1}}{{G}}{{W}} is {{G}}{{W}}");
}
