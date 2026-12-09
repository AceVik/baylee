//! `cards/sets/2006/src/tsp/penumbra_spider.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::Color;

fn penumbra_spider() -> CardIndex {
    card_index("47678f44-b595-492e-af00-4e73f941e24e")
}

#[test]
fn penumbra_spider_has_reach_and_creates_black_reach_spider_token_on_death() {
    let mut e = lk::game(
        SEED,
        &[penumbra_spider()],
        &[serra_angel()],
        &[vindicate()],
        &[],
    );
    let spider = lk::obj(&e, lk::P0, penumbra_spider());
    let angel = lk::obj(&e, lk::P1, serra_angel());

    // Reach blocks flying Serra Angel cleanly.
    reach_their_main_phase(&mut e, lk::P1);
    let offer = lk::attack(&mut e, &[angel]);
    assert!(lk::may_block(&offer, spider, angel));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    reach_their_main_phase(&mut e, lk::P0);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Black, 2)],
    );
    lk::cast_at(&mut e, lk::P0, vindicate(), &[spider], &[]);
    assert!(in_graveyard(&e, lk::P0, penumbra_spider()).is_some());

    let token = e
        .state()
        .battlefield_view()
        .iter()
        .copied()
        .find(|id| *id != angel)
        .expect("2/4 black Spider token created");
    assert_eq!(pt(&e, token), (2, 4));
    assert!(keywords(&e, token).contains(KeywordSet::REACH));
    assert!(
        e.state()
            .object(token)
            .unwrap()
            .characteristics()
            .colors
            .contains(Color::Black)
    );
}
