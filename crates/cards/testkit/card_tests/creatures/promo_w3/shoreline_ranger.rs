//! `cards/creatures/promo_w3/shoreline_ranger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn shoreline_ranger() -> CardIndex {
    card_index("606fbf99-d3e3-4131-b991-3cb71c003834")
}

/// Shoreline Ranger ({5}{U} 3/4 Flying Bird Soldier Ranger):
/// "Islandcycling {2}"
#[test]
fn shoreline_ranger_islandcycles_for_an_island_and_flies_as_3_4() {
    let mut e = Duel::new(SEED, island())
        .battlefield(0, &[shoreline_ranger()])
        .hand(0, &[shoreline_ranger()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    let ranger = lk::obj(&e, lk::P0, shoreline_ranger());
    assert_eq!(pt(&e, ranger), (3, 4));
    assert!(keywords(&e, ranger).contains(KeywordSet::FLYING));

    let lib_before = library_size(&e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, lk::P0, shoreline_ranger(), 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        prompt,
        ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(prompt, ChoicePrompt::SearchLibrary);
    let found = options[0];
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![found],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(in_graveyard(&e, lk::P0, shoreline_ranger()).is_some());
    assert_eq!(lk::zone_of(&e, found), Zone::Hand);
    assert_eq!(library_size(&e, lk::P0), lib_before - 1);
}
