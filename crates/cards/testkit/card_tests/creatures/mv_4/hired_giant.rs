//! `cards/creatures/mv_4/hired_giant.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::{HouseRules, RULES_REVISION};

const P2: PlayerId = PlayerId::new(2);

/// Hired Giant is cast at a table of three, beside an Archivist of Oghma
/// ("Whenever an opponent searches their library, you gain 1 life and draw a
/// card"), at the rules of `revision`.
fn giant_cast(revision: u16) -> Engine<RegistryLookup> {
    let mut e = Duel::table(SEED, forest(), 3)
        .battlefield(0, &[index::ARCHIVIST_OF_OGHMA])
        .hand(0, &[index::HIRED_GIANT])
        .house_rules(HouseRules {
            rules_revision: revision,
            ..HouseRules::default()
        })
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut e, lk::P0, index::HIRED_GIANT);
    e
}

/// "Each other player may search their library for a land card and put that
/// card onto the battlefield. Then each player who searched their library
/// this way shuffles." One declines and has not searched; the other finds a
/// Forest, which enters untapped.
#[test]
fn hired_giant_lets_each_other_player_search_for_a_land_or_decline() {
    let mut e = giant_cast(RULES_REVISION);
    let order = |e: &Engine<RegistryLookup>, seat| {
        e.state().zones.list(ZoneLocation::Library(seat)).clone()
    };
    let before = [lk::P1, P2].map(|seat| order(&e, seat));

    assert_eq!(lk::until_asked(&mut e), lk::P1);
    lk::yes_no(&mut e, false);
    assert_eq!(lk::until_asked(&mut e), P2);
    lk::yes_no(&mut e, true);
    let Pending::ChooseCards {
        player: P2,
        options,
        ..
    } = e.pending().clone()
    else {
        panic!("P2 searches, got {:?}", e.pending());
    };
    let land = options[0];
    let objects = vec![land];
    e.apply(P2, PlayerAction::ChooseObjects { objects })
        .unwrap();
    lk::settle(&mut e);

    assert_eq!(order(&e, lk::P1), before[0], "not searched, not shuffled");
    assert_eq!(order(&e, P2).len(), before[1].len() - 1);
    assert_eq!(all_on_battlefield(&e, P2, forest()), [land]);
    assert!(!lk::tapped(&e, land));
    assert!(on_battlefield(&e, lk::P1, forest()).is_none());
    assert_eq!(e.state().players[0].life, 21, "one opponent searched");
}

/// Below rules revision 6 the card was a stub and asked nobody.
#[test]
fn hired_giant_did_nothing_below_revision_6() {
    let mut e = giant_cast(5);
    lk::settle(&mut e);
    assert!(on_battlefield(&e, lk::P0, index::HIRED_GIANT).is_some());
    assert!(on_battlefield(&e, P2, forest()).is_none());
    assert_eq!(e.state().players[0].life, 20);
}
