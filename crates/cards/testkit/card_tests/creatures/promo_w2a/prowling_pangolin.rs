//! `cards/creatures/promo_w2a/prowling_pangolin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn prowling_pangolin() -> CardIndex {
    card_index("92042cad-09f5-464f-85ad-baad27e6d1eb")
}

/// Prowling Pangolin ({3}{B}{B} 6/5 Pangolin Beast):
/// "When this creature enters, any player may sacrifice two creatures of their
/// choice. If a player does, sacrifice this creature."
#[test]
fn prowling_pangolin_opponent_sacrifices_two_creatures_to_make_controller_sacrifice_it() {
    let mut e = lk::game(
        SEED,
        &[],
        &[llanowar_elves(); 2],
        &[prowling_pangolin()],
        &[],
    );
    let opp_elves = all_on_battlefield(&e, lk::P1, llanowar_elves());
    assert_eq!(opp_elves.len(), 2);

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 5)]);
    cast_with_floating(&mut e, lk::P0, prowling_pangolin());
    // P0 controls only Prowling Pangolin (1 creature < 2), so P1 is asked.
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: opp_elves.clone(),
        },
    )
    .unwrap();
    lk::settle(&mut e);

    for elf in opp_elves {
        assert_eq!(lk::zone_of(&e, elf), Zone::Graveyard);
    }
    assert!(
        on_battlefield(&e, lk::P0, prowling_pangolin()).is_none(),
        "Prowling Pangolin was sacrificed"
    );
    assert!(in_graveyard(&e, lk::P0, prowling_pangolin()).is_some());
}

#[test]
fn prowling_pangolin_stays_on_battlefield_when_no_player_pays() {
    let mut e = lk::game(
        SEED,
        &[],
        &[llanowar_elves(); 2],
        &[prowling_pangolin()],
        &[],
    );

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 5)]);
    cast_with_floating(&mut e, lk::P0, prowling_pangolin());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);

    let pangolin = lk::obj(&e, lk::P0, prowling_pangolin());
    assert_eq!(pt(&e, pangolin), (6, 5));
    assert_eq!(all_on_battlefield(&e, lk::P1, llanowar_elves()).len(), 2);
}
