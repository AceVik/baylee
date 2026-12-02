//! `cards/creatures/promo_w3/bringer_of_the_green_dawn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn bringer_of_the_green_dawn() -> CardIndex {
    card_index("f0548af1-d1cc-44d1-b5a0-f013563f29de")
}

/// Bringer of the Green Dawn ({7}{G}{G} 5/5 Trample Bringer):
/// "You may pay {W}{U}{B}{R}{G} rather than pay this spell's mana cost."
/// "At the beginning of your upkeep, you may create a 3/3 green Beast creature
/// token."
#[test]
fn bringer_of_the_green_dawn_casts_for_wubrg_and_creates_3_3_beast_in_upkeep() {
    let mut e = lk::game(SEED, &[], &[], &[bringer_of_the_green_dawn()], &[]);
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
    cast_with_floating(&mut e, lk::P0, bringer_of_the_green_dawn());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Alternative(0));
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let bringer = lk::obj(&e, lk::P0, bringer_of_the_green_dawn());
    assert_eq!(pt(&e, bringer), (5, 5));
    assert!(keywords(&e, bringer).contains(KeywordSet::TRAMPLE));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    let e_yes = lk::game_with(SEED, &[bringer_of_the_green_dawn()], &[], &[], &[], |e| {
        lk::yes_no(e, true);
    });
    let tokens = tokens_of(&e_yes, lk::P0);
    assert_eq!(tokens.len(), 1);
    let printed = e_yes.state().object(tokens[0]).unwrap().token.unwrap();
    assert_eq!(printed.name, "Beast");
    assert_eq!(pt(&e_yes, tokens[0]), (3, 3));
    assert!(printed.colors.contains(baylee_core::color::Color::Green));

    let e_no = lk::game_with(SEED, &[bringer_of_the_green_dawn()], &[], &[], &[], |e| {
        lk::yes_no(e, false);
    });
    assert!(tokens_of(&e_no, lk::P0).is_empty());
}
