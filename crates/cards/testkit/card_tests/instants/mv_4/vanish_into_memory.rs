//! Vanish into Memory, played: power in cards now, toughness in cards when it is back.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d3beb624-f589-4ed5-97a0-11ad61481250")
}

#[test]
fn it_draws_by_power_and_discards_by_toughness() {
    let mut e = kit::game_now(SEED, &[], &[index::CRAW_WURM], &[card()], &[]);
    let wurm = kit::obj(&e, P1, index::CRAW_WURM);
    kit::float(&mut e, P0, &[(ManaColor::White, 2), (ManaColor::Blue, 2)]);
    kit::cast_at(&mut e, P0, card(), &[wurm], &[]);
    assert_eq!(kit::cards_in_hand(&e, P0), 6);
    assert_eq!(kit::zone_of(&e, wurm), Zone::Exile);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
            && e.state().turn.active == P0
            && e.state().turn.step == Step::Upkeep
    });
    assert_eq!(
        kit::zone_of(&e, wurm),
        Zone::Battlefield,
        "back before the discard"
    );
    assert_eq!(
        e.state().object(wurm).unwrap().controller,
        P1,
        "under its owner's control"
    );
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, min, max), (P0, 4, 4));
    kit::choose(&mut e, &options[..4]);
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), 2);
}

#[test]
fn a_token_never_returns_and_nothing_is_discarded() {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), index::DRAGON_FODDER], &[]);
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::White, 2),
            (ManaColor::Blue, 2),
            (ManaColor::Red, 2),
        ],
    );
    kit::cast_at(&mut e, P0, index::DRAGON_FODDER, &[], &[]);
    let goblin = tokens_of(&e, P0)[0];
    kit::cast_at(&mut e, P0, card(), &[goblin], &[]);
    let hand = kit::cards_in_hand(&e, P0);
    assert_eq!(hand, 1);
    kit::next_main(&mut e, P0);
    assert_eq!(
        kit::cards_in_hand(&e, P0),
        hand + 1,
        "only the card for the turn"
    );
}
