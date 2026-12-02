//! `cards/creatures/promo_w4/okiba_gang_shinobi.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn okiba_gang_shinobi() -> CardIndex {
    card_index("efe3b58f-6f83-45d5-beb1-7dde1cae9dd7")
}

/// Okiba-Gang Shinobi ({3}{B}{B} 3/2 Rat Ninja):
/// "Ninjutsu {3}{B}"
/// "Whenever this creature deals combat damage to a player, that player
/// discards two cards."
#[test]
fn okiba_gang_shinobi_ninjutsus_in_and_makes_damaged_player_discard_two() {
    let mut e = lk::game(
        SEED,
        &[ornithopter()],
        &[],
        &[okiba_gang_shinobi()],
        &[forest(), swamp(), island()],
    );
    let thopter = lk::obj(&e, lk::P0, ornithopter());
    let opp_f = in_hand(&e, lk::P1, forest()).unwrap();
    let opp_s = in_hand(&e, lk::P1, swamp()).unwrap();

    let _offer = lk::attack(&mut e, &[thopter]);
    lk::block(&mut e, &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 3), (ManaColor::Black, 1)],
    );
    activate(&mut e, lk::P0, okiba_gang_shinobi(), 0);
    let Pending::ChooseCards {
        player,
        prompt: ChoicePrompt::CostReturn,
        ..
    } = e.pending().clone()
    else {
        panic!("expected CostReturn prompt, got {:?}", e.pending());
    };
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![thopter],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(lk::zone_of(&e, thopter), Zone::Hand);
    let shinobi = lk::obj(&e, lk::P0, okiba_gang_shinobi());
    assert_eq!(pt(&e, shinobi), (3, 2));

    // Combat damage deals 3 and forces P1 to discard 2 cards.
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(player, lk::P1);
    assert_eq!((min, max), (2, 2));
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![opp_f, opp_s],
        },
    )
    .unwrap();
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 17);
    assert_eq!(lk::zone_of(&e, opp_f), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, opp_s), Zone::Graveyard);
    assert_eq!(hand_size(&e, lk::P1), 1);
}
