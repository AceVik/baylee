//! `cards/creatures/jud/wormfang_newt.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn wormfang_newt() -> CardIndex {
    card_index("be014a79-5550-4f79-8789-b4d6783d7ec8")
}

/// Wormfang Newt ({1}{U} 2/2 Nightmare Salamander Beast):
/// "When this creature enters, exile a land you control."
/// "When this creature leaves the battlefield, return the exiled card to the
/// battlefield under its owner's control."
#[test]
fn wormfang_newt_exiles_your_land_and_returns_it_when_newt_leaves() {
    let mut e = lk::game(
        SEED,
        &[island(), plains()],
        &[swamp()],
        &[wormfang_newt(), unsummon()],
        &[],
    );
    let p0_island = lk::obj(&e, lk::P0, island());
    let p0_plains = lk::obj(&e, lk::P0, plains());
    let p1_swamp = lk::obj(&e, lk::P1, swamp());

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut e, lk::P0, wormfang_newt());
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
    assert!(options.contains(&p0_plains));
    assert!(!options.contains(&p1_swamp));

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![p0_island],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    let newt = lk::obj(&e, lk::P0, wormfang_newt());
    assert_eq!(pt(&e, newt), (2, 2));
    assert_eq!(lk::zone_of(&e, p0_island), Zone::Exile);

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut e, lk::P0, unsummon(), &[newt], &[]);

    assert!(in_hand(&e, lk::P0, wormfang_newt()).is_some());
    assert_eq!(lk::zone_of(&e, p0_island), Zone::Battlefield);
    assert_eq!(e.state().object(p0_island).unwrap().controller, lk::P0);
}
