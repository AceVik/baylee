//! Seht's Tiger: for a turn one color cannot touch you.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const TIGER: CardIndex = index::SEHT_S_TIGER;
const BOLT: CardIndex = index::LIGHTNING_BOLT;

/// Whom player 1's Bolt may be aimed at after the Tiger chose `color`.
fn after(color: ManaColor) -> (bool, bool) {
    let mut e = kit::game_now(SEED, &[], &[], &[TIGER], &[BOLT]);
    kit::float(&mut e, P0, &[(ManaColor::White, 4)]);
    cast_with_floating(&mut e, P0, TIGER);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    e.apply(P0, PlayerAction::ChooseColor(color)).unwrap();
    kit::settle(&mut e);
    let tiger = kit::obj(&e, P0, TIGER);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P1),
    );
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P1, BOLT);
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = e.pending()
    else {
        panic!("the Bolt asks for a target: {:?}", e.pending());
    };
    (player_options.contains(&P0), options.contains(&tiger))
}

/// "When this creature enters, you gain protection from the color of your
/// choice until end of turn": you, and not the Tiger.
#[test]
fn you_are_protected_from_the_chosen_color_alone() {
    assert_eq!(after(ManaColor::Red), (false, true));
    assert_eq!(after(ManaColor::Black), (true, true));
}
