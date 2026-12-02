//! `cards/creatures/promo_w3/bringer_of_the_blue_dawn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn bringer_of_the_blue_dawn() -> CardIndex {
    card_index("7d4676fa-4bfe-43b4-9241-c2a33214852a")
}

/// Bringer of the Blue Dawn ({7}{U}{U} 5/5 Trample Bringer):
/// "You may pay {W}{U}{B}{R}{G} rather than pay this spell's mana cost."
/// "At the beginning of your upkeep, you may draw two cards."
#[test]
fn bringer_of_the_blue_dawn_casts_for_wubrg_and_draws_two_in_upkeep() {
    let mut e = lk::game(SEED, &[], &[], &[bringer_of_the_blue_dawn()], &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::White, 1),
            (ManaColor::Blue, 1),
            (ManaColor::Black, 1),
            (ManaColor::Red, 1),
            (ManaColor::Green, 1),
        ],
    );
    cast_with_floating(&mut e, lk::P0, bringer_of_the_blue_dawn());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Alternative(0));
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let bringer = lk::obj(&e, lk::P0, bringer_of_the_blue_dawn());
    assert_eq!(pt(&e, bringer), (5, 5));
    assert!(keywords(&e, bringer).contains(KeywordSet::TRAMPLE));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    let e_yes = lk::game_with(SEED, &[bringer_of_the_blue_dawn()], &[], &[], &[], |e| {
        lk::yes_no(e, true);
    });
    let e_no = lk::game_with(SEED, &[bringer_of_the_blue_dawn()], &[], &[], &[], |e| {
        lk::yes_no(e, false);
    });
    assert_eq!(
        hand_size(&e_yes, lk::P0),
        hand_size(&e_no, lk::P0) + 2,
        "accepting upkeep trigger drew two cards"
    );
}
