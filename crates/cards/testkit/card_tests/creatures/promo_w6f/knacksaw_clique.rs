//! `cards/creatures/promo_w6f/knacksaw_clique.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn knacksaw_clique() -> CardIndex {
    card_index("06af8e20-6f60-400d-9120-c99311232dde")
}

/// Knacksaw Clique ({3}{U} 1/4 Faerie Rogue):
/// "Flying"
/// "{1}{U}, {Q}: Target opponent exiles the top card of their library. Until
/// end of turn, you may play that card."
#[test]
fn knacksaw_clique_untaps_to_exile_opponents_top_card_and_lets_you_cast_it_this_turn() {
    let mut e = lk::game(SEED, &[knacksaw_clique()], &[], &[], &[lightning_bolt()]);
    let clique = lk::obj(&e, lk::P0, knacksaw_clique());
    let top_bolt = hand_to_library_top(&mut e, lk::P1, lightning_bolt());

    assert_eq!(pt(&e, clique), (1, 4));
    assert!(keywords(&e, clique).contains(KeywordSet::FLYING));

    // Cannot pay {Q} while untapped.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Blue, 1)],
    );
    assert!(!lk::offered(&e, knacksaw_clique(), lk::P0, 0));

    // Attack to tap Knacksaw Clique, then activate {1}{U}, {Q} in second main.
    let _ = lk::attack(&mut e, &[clique]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert!(lk::tapped(&e, clique));
    assert_eq!(lk::life(&e, lk::P1), 19);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Blue, 1)],
    );
    assert!(lk::offered(&e, knacksaw_clique(), lk::P0, 0));
    lk::use_ability(&mut e, lk::P0, knacksaw_clique(), 0, &[], &[lk::P1]);

    assert!(!lk::tapped(&e, clique), "{{Q}} untaps Knacksaw Clique");
    assert_eq!(lk::zone_of(&e, top_bolt), Zone::Exile);

    // You may cast the exiled Lightning Bolt this turn using your mana.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    assert!(priority_offer(&e).castable.contains(&top_bolt));
    e.apply(lk::P0, PlayerAction::CastSpell { card: top_bolt })
        .unwrap();
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 16);
    assert_eq!(lk::zone_of(&e, top_bolt), Zone::Graveyard);
}
