//! `cards/creatures/mv_15/earthquake_dragon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn earthquake_dragon() -> CardIndex {
    card_index("1903200d-0350-48a9-ac7c-b851f7df647f")
}

/// "This spell costs {X} less to cast, where X is the total mana value of
/// Dragons you control." Ours: Shivan Dragon (6); Grizzly Bears (2) is no
/// Dragon, and their Shivan Dragon is not ours. {14}{G} - 6 = {8}{G}: eight
/// colorless are not enough without the {G}, and with it nothing is left.
#[test]
fn earthquake_dragon_costs_less_by_the_mana_value_of_your_dragons() {
    let mut e = lk::game(
        SEED,
        &[index::SHIVAN_DRAGON, index::GRIZZLY_BEARS],
        &[index::SHIVAN_DRAGON],
        &[earthquake_dragon()],
        &[],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 8)]);
    assert!(
        !lk::castable(&e, lk::P0, earthquake_dragon()),
        "the reduction pays generic mana only, never the {{G}}"
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    assert!(lk::castable(&e, lk::P0, earthquake_dragon()));
    cast_with_floating(&mut e, lk::P0, earthquake_dragon());
    lk::settle(&mut e);
    let dragon = lk::obj(&e, lk::P0, earthquake_dragon());
    assert_eq!(
        lk::pool_total(&e, lk::P0),
        0,
        "it cost exactly {{8}}{{G}}: only our Dragon counted"
    );
    assert!(keywords(&e, dragon).contains(KeywordSet::FLYING.union(KeywordSet::TRAMPLE)));
}

/// "Dragons you control" names no card type: every Dragon permanent counts
/// (CR 109.2, 205.3m), not Dragon creatures alone. Firdoch Core is a
/// Kindred artifact with changeling, so every creature type, and no
/// creature: its mana value 3 takes {14}{G} to {11}{G}.
#[test]
fn earthquake_dragon_counts_a_dragon_that_is_no_creature() {
    let mut e = lk::game(
        SEED,
        &[index::FIRDOCH_CORE],
        &[],
        &[earthquake_dragon()],
        &[],
    );
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 10), (ManaColor::Green, 1)],
    );
    assert!(
        !lk::castable(&e, lk::P0, earthquake_dragon()),
        "three less, and no more"
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    assert!(
        lk::castable(&e, lk::P0, earthquake_dragon()),
        "the Kindred Dragon counts"
    );
    cast_with_floating(&mut e, lk::P0, earthquake_dragon());
    lk::settle(&mut e);
    assert_eq!(lk::pool_total(&e, lk::P0), 0, "it cost exactly {{11}}{{G}}");
    assert!(on_battlefield(&e, lk::P0, earthquake_dragon()).is_some());
}

/// "{2}{G}, Sacrifice a land: Return this card from your graveyard to your
/// hand." Not offered on the battlefield; from the graveyard it takes the
/// mana and one land.
#[test]
fn earthquake_dragon_returns_from_the_graveyard_for_mana_and_a_land() {
    let mut e = lk::game(
        SEED,
        &[
            earthquake_dragon(),
            forest(),
            forest(),
            index::GRIZZLY_BEARS,
        ],
        &[],
        &[],
        &[],
    );
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    assert!(
        !lk::offered(&e, earthquake_dragon(), lk::P0, 1),
        "the ability works only from the graveyard"
    );
    let dragon = lk::obj(&e, lk::P0, earthquake_dragon());
    bury(&mut e, &[dragon]);
    e.refresh_offer();
    assert!(lk::offered(&e, earthquake_dragon(), lk::P0, 1));
    activate(&mut e, lk::P0, earthquake_dragon(), 1);
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        panic!("the land to sacrifice is chosen, got {:?}", e.pending())
    };
    assert_eq!((min, max), (1, 1), "a land");
    assert_eq!(
        options.len(),
        2,
        "our two Forests, not the Bears: {options:?}"
    );
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![options[0]],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert!(
        in_hand(&e, lk::P0, earthquake_dragon()).is_some(),
        "back in hand"
    );
    assert_eq!(lk::pool_total(&e, lk::P0), 0, "{{2}}{{G}} paid");
    assert!(
        in_graveyard(&e, lk::P0, forest()).is_some(),
        "a Forest went"
    );
    assert!(on_battlefield(&e, lk::P0, forest()).is_some(), "one stays");
}
