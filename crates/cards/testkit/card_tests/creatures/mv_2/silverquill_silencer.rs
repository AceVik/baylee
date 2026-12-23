//! Silverquill Silencer, played: the named spell costs its caster life and gives you a card.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("df9ab83c-850a-4be7-89cd-5122353081f6")
}

#[test]
fn the_named_spell_hurts_an_opponent_only() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[card(), lightning_bolt()],
        &[lightning_bolt(), ornithopter()],
    );
    kit::float(&mut e, P0, &[(ManaColor::White, 1), (ManaColor::Black, 1)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCardName { .. })
    });
    e.apply(
        P0,
        PlayerAction::ChooseCardName {
            card: lightning_bolt(),
            face: 0,
        },
    )
    .unwrap();
    kit::settle(&mut e);

    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, lightning_bolt(), &[], &[P1]);
    assert_eq!(
        (kit::life(&e, P0), kit::life(&e, P1)),
        (20, 17),
        "yours costs you nothing"
    );
    assert_eq!(kit::cards_in_hand(&e, P0), 0);

    kit::to_step(&mut e, P1, Step::End);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P1, lightning_bolt(), &[], &[P0]);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (17, 14));
    assert_eq!(kit::cards_in_hand(&e, P0), 1, "you draw");
}
