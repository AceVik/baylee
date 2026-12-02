//! `cards/creatures/promo_w3/bringer_of_the_black_dawn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn bringer_of_the_black_dawn() -> CardIndex {
    card_index("a9f98ad5-e8d4-4142-a19f-3368b85d1c95")
}

/// Bringer of the Black Dawn ({7}{B}{B} 5/5 Trample Bringer):
/// "You may pay {W}{U}{B}{R}{G} rather than pay this spell's mana cost."
/// "At the beginning of your upkeep, you may pay 2 life. If you do, search
/// your library for a card, then shuffle and put that card on top."
#[test]
fn bringer_of_the_black_dawn_casts_for_wubrg_alt_cost() {
    let mut e = lk::game(SEED, &[], &[], &[bringer_of_the_black_dawn()], &[]);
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
    cast_with_floating(&mut e, lk::P0, bringer_of_the_black_dawn());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Alternative(0));
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let bringer = lk::obj(&e, lk::P0, bringer_of_the_black_dawn());
    assert_eq!(pt(&e, bringer), (5, 5));
    assert!(keywords(&e, bringer).contains(KeywordSet::TRAMPLE));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
}

#[test]
fn bringer_of_the_black_dawn_upkeep_pays_2_life_to_tutor_to_top_or_declines() {
    let mut picked = None;
    let e_yes = lk::game_with(
        SEED,
        &[bringer_of_the_black_dawn()],
        &[],
        &[],
        &[],
        |e| match e.pending().clone() {
            Pending::YesNo { .. } => lk::yes_no(e, true),
            Pending::ChooseCards {
                player, options, ..
            } => {
                let card = options[0];
                picked = Some(card);
                e.apply(
                    player,
                    PlayerAction::ChooseObjects {
                        objects: vec![card],
                    },
                )
                .unwrap();
            }
            other => panic!("unexpected upkeep prompt: {other:?}"),
        },
    );
    let chosen = picked.expect("searched library in upkeep");
    assert_eq!(lk::life(&e_yes, lk::P0), 18, "paid 2 life");
    assert_eq!(
        e_yes
            .state()
            .zones
            .list(ZoneLocation::Library(lk::P0))
            .last()
            .copied(),
        Some(chosen),
        "chosen card was put on top of library after shuffle"
    );

    let e_no = lk::game_with(
        SEED,
        &[bringer_of_the_black_dawn()],
        &[],
        &[],
        &[],
        |e| match e.pending().clone() {
            Pending::YesNo { .. } => lk::yes_no(e, false),
            other => panic!("unexpected prompt after declining: {other:?}"),
        },
    );
    assert_eq!(lk::life(&e_no, lk::P0), 20);
}
