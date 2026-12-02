//! `cards/creatures/promo_w3/riptide_survivor.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn riptide_survivor() -> CardIndex {
    card_index("10a64ae9-919f-4c04-8c8a-cce12554502c")
}

/// Riptide Survivor ({2}{U} 2/1 Human Wizard):
/// "Morph {1}{U}{U}"
/// "When this creature is turned face up, discard two cards, then draw three
/// cards."
#[test]
fn riptide_survivor_morph_discards_two_then_draws_three() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[
            riptide_survivor(),
            grizzly_bears(),
            llanowar_elves(),
            scathe_zombies(),
        ],
        &[],
    );
    let bear = in_hand(&e, lk::P0, grizzly_bears()).unwrap();
    let elf = in_hand(&e, lk::P0, llanowar_elves()).unwrap();

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, riptide_survivor());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let survivor = lk::obj(&e, lk::P0, riptide_survivor());
    assert!(
        e.state()
            .object(survivor)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    let hand_before = e.state().zones.list(ZoneLocation::Hand(lk::P0)).len();
    assert_eq!(hand_before, 3);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Blue, 2)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: survivor,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {1}{U}{U}");
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!((min, max), (2, 2));
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![bear, elf],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(pt(&e, survivor), (2, 1));
    assert_eq!(lk::zone_of(&e, bear), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, elf), Zone::Graveyard);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(),
        hand_before - 2 + 3,
        "discarded 2 then drew 3"
    );
}
