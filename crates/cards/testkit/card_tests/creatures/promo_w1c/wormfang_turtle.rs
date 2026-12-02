//! `cards/creatures/jud/wormfang_turtle.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn wormfang_turtle() -> CardIndex {
    card_index("771f9ba4-6c65-4497-ad48-869994435556")
}

/// Wormfang Turtle ({2}{U} 2/4 Nightmare Turtle Beast):
/// "When this creature enters, exile a land you control."
/// "When this creature leaves the battlefield, return the exiled card to the
/// battlefield under its owner's control."
#[test]
fn wormfang_turtle_exiles_your_land_and_returns_it_when_turtle_exiled() {
    let mut e = lk::game(
        SEED,
        &[island(), forest()],
        &[swamp()],
        &[wormfang_turtle(), swords_to_plowshares()],
        &[],
    );
    let p0_island = lk::obj(&e, lk::P0, island());
    let p0_forest = lk::obj(&e, lk::P0, forest());
    let p1_swamp = lk::obj(&e, lk::P1, swamp());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, wormfang_turtle());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!("waited for land exile choice");
    };
    assert_eq!((min, max), (1, 1));
    assert!(options.contains(&p0_island));
    assert!(options.contains(&p0_forest));
    assert!(!options.contains(&p1_swamp));

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![p0_forest],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    let turtle = lk::obj(&e, lk::P0, wormfang_turtle());
    assert_eq!(pt(&e, turtle), (2, 4));
    assert_eq!(lk::zone_of(&e, p0_forest), Zone::Exile);

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut e, lk::P0, swords_to_plowshares(), &[turtle], &[]);

    assert_eq!(lk::zone_of(&e, turtle), Zone::Exile);
    assert_eq!(lk::zone_of(&e, p0_forest), Zone::Battlefield);
    assert_eq!(e.state().object(p0_forest).unwrap().controller, lk::P0);
}
