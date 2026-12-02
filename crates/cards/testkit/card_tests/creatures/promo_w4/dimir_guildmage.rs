//! `cards/creatures/promo_w4/dimir_guildmage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn dimir_guildmage() -> CardIndex {
    card_index("1b6c67e5-5913-4db9-85d9-8dae57da02ee")
}

/// Dimir Guildmage ({U/B}{U/B} 2/2 Human Wizard):
/// "{3}{U}: Target player draws a card. Activate only as a sorcery."
/// "{3}{B}: Target player discards a card. Activate only as a sorcery."
#[test]
fn dimir_guildmage_casts_with_hybrid_mana_and_activates_sorcery_speed_draw_and_discard() {
    let mut e = lk::game(SEED, &[], &[], &[dimir_guildmage()], &[grizzly_bears()]);
    let opp_bear = in_hand(&e, lk::P1, grizzly_bears()).unwrap();

    // Hybrid {U/B}{U/B} can be paid with {U}{U}.
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 2)]);
    assert!(lk::castable(&e, lk::P0, dimir_guildmage()));
    cast_with_floating(&mut e, lk::P0, dimir_guildmage());
    lk::settle(&mut e);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    let mage = lk::obj(&e, lk::P0, dimir_guildmage());
    assert_eq!(pt(&e, mage), (2, 2));

    // Ability 0: {3}{U} target player draws a card.
    let hand_before = hand_size(&e, lk::P0);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 3), (ManaColor::Blue, 1)],
    );
    lk::use_ability(&mut e, lk::P0, dimir_guildmage(), 0, &[], &[lk::P0]);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(hand_size(&e, lk::P0), hand_before + 1);

    // Ability 1: {3}{B} target player discards a card.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 3), (ManaColor::Black, 1)],
    );
    activate(&mut e, lk::P0, dimir_guildmage(), 1);
    lk::aim(&mut e, &[], &[lk::P1]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { player, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert_eq!(player, lk::P1);
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![opp_bear],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Graveyard);

    // Sorcery-speed restriction: neither ability is offered on opponent's turn.
    reach_their_main_phase(&mut e, lk::P1);
    lk::pass_once(&mut e);
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 3),
            (ManaColor::Blue, 1),
            (ManaColor::Black, 1),
        ],
    );
    assert!(!lk::offered(&e, dimir_guildmage(), lk::P0, 0));
    assert!(!lk::offered(&e, dimir_guildmage(), lk::P0, 1));
}
