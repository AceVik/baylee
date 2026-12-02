//! `crates/cards/sets/2005/src/psal/sanguine_praetor.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn sanguine_praetor() -> CardIndex {
    card_index("af6124cf-e8c5-44f3-964a-4ac0caa6f22b")
}

/// Sanguine Praetor ({6}{B}{B} 7/5 Avatar Praetor):
/// "{B}, Sacrifice a creature: Destroy each creature with the same mana value
/// as the sacrificed creature."
#[test]
fn sanguine_praetor_destroys_only_creatures_matching_sacrificed_mana_value() {
    let mut e = lk::game(
        SEED,
        &[sanguine_praetor(), index::GRIZZLY_BEARS],
        &[
            index::SAVANNAH_LIONS,
            index::GRIZZLY_BEARS,
            index::HILL_GIANT,
        ],
        &[],
        &[],
    );
    let praetor = lk::obj(&e, lk::P0, sanguine_praetor());
    let my_bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&e, lk::P1, index::SAVANNAH_LIONS);
    let their_bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);

    // Sacrifice MV 2 Grizzly Bears -> destroys MV 2 opponent Bears, spares MV 1, MV 4, MV 8.
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
    activate(&mut e, lk::P0, sanguine_praetor(), 0);
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&my_bears) && options.contains(&praetor));
    assert!(!options.contains(&their_bears));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![my_bears],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, my_bears), Zone::Graveyard);
    assert_eq!(
        lk::zone_of(&e, their_bears),
        Zone::Graveyard,
        "MV 2 matches sacrificed Grizzly Bears"
    );
    assert_eq!(lk::zone_of(&e, lions), Zone::Battlefield, "MV 1 survives");
    assert_eq!(lk::zone_of(&e, giant), Zone::Battlefield, "MV 4 survives");
    assert_eq!(lk::zone_of(&e, praetor), Zone::Battlefield, "MV 8 survives");
}
