//! `cards/creatures/promo_w1a/noble_benefactor.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn noble_benefactor() -> CardIndex {
    card_index("78c1d6fe-38e4-40c4-9252-87ff272247ad")
}

/// Noble Benefactor ({2}{U} 2/2 Human Cleric):
/// "When this creature dies, each player may search their library for a card
/// and put that card into their hand. Then each player who searched their
/// library this way shuffles."
#[test]
fn noble_benefactor_lets_each_player_search_for_a_card_or_decline_on_death() {
    let mut e = lk::game_now(SEED, &[noble_benefactor()], &[], &[lightning_bolt()], &[]);
    let cleric = lk::obj(&e, lk::P0, noble_benefactor());
    let p0_lib_before = library_size(&e, lk::P0);
    let p1_lib_before = library_size(&e, lk::P1);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[cleric], &[]);

    // APNAP: P0 searches first and picks a card.
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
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
    assert_eq!(player, lk::P0);
    assert_eq!(
        (min, max),
        (1, 1),
        "a yes to \"a card\" finds one (CR 701.23d)"
    );
    let p0_pick = options[0];
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![p0_pick],
        },
    )
    .unwrap();

    // Then P1 is asked, declines, and has not searched: that library is not
    // shuffled.
    let p1_order = e.state().zones.list(ZoneLocation::Library(lk::P1)).clone();
    assert_eq!(lk::until_asked(&mut e), lk::P1);
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, noble_benefactor()).is_some());
    assert_eq!(lk::zone_of(&e, p0_pick), Zone::Hand);
    assert_eq!(library_size(&e, lk::P0), p0_lib_before - 1);
    assert_eq!(hand_size(&e, lk::P0), 1);
    assert_eq!(library_size(&e, lk::P1), p1_lib_before);
    assert_eq!(
        *e.state().zones.list(ZoneLocation::Library(lk::P1)),
        p1_order
    );
    assert_eq!(hand_size(&e, lk::P1), 0);
}

/// Below rules revision 6 neither player was asked: both libraries were
/// searched and shuffled.
#[test]
fn noble_benefactor_searched_both_libraries_unasked_before() {
    let board = [noble_benefactor()];
    let mut e = lk::game_at(5, SEED, &board, &[], &[lightning_bolt()], &[]);
    let cleric = lk::obj(&e, lk::P0, noble_benefactor());
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[cleric], &[]);
    for seat in [lk::P0, lk::P1] {
        let order = e.state().zones.list(ZoneLocation::Library(seat)).clone();
        pass_until(&mut e, |e| !matches!(e.pending(), Pending::Priority { .. }));
        let Pending::ChooseCards { player, min, .. } = *e.pending() else {
            panic!("the search itself was expected, got {:?}", e.pending());
        };
        assert_eq!((player, min), (seat, 0));
        let objects = vec![];
        e.apply(seat, PlayerAction::ChooseObjects { objects })
            .unwrap();
        assert_ne!(*e.state().zones.list(ZoneLocation::Library(seat)), order);
    }
}
