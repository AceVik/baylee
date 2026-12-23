//! Wishmonger: any player may pay, and the target's controller names the
//! color.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f68b90af-9502-4d99-aadf-2bfcea8a655a")
}

/// Player 1 pays for the Bears of player 0, who names black.
#[test]
fn an_opponent_may_activate_it_and_you_choose() {
    let own = [card(), index::GRIZZLY_BEARS];
    let mut e = kit::game_now(SEED, &own, &[], &[], &[index::TERROR]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let monger = kit::obj(&e, P0, card());
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Colorless, 2)]);
    e.apply(
        P1,
        PlayerAction::ActivateAbility {
            source: monger,
            ability_index: 0,
        },
    )
    .unwrap();
    kit::aim(&mut e, &[bears], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    let Pending::ChooseColor { player, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(player, P0, "its controller chooses");
    e.apply(P0, PlayerAction::ChooseColor(ManaColor::Black))
        .unwrap();
    kit::settle(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Black, 2)]);
    let terror = in_hand(&e, P1, index::TERROR).unwrap();
    e.apply(P1, PlayerAction::CastSpell { card: terror })
        .unwrap();
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is owed, got {:?}", e.pending());
    };
    assert_eq!(
        options.as_slice(),
        &[monger],
        "the Bears are protected from black"
    );
}
