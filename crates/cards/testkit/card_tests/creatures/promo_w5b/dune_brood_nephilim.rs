//! `crates/cards/sets/2006/src/gpt/dune_brood_nephilim.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::subtypes;

fn dune_brood_nephilim() -> CardIndex {
    card_index("634bd800-8caa-47ae-8b70-2c66baf9a355")
}

/// Dune-Brood Nephilim ({B}{R}{G}{W} 3/3 Nephilim):
/// "Whenever this creature deals combat damage to a player, create a 1/1
/// colorless Sand creature token for each land you control."
#[test]
fn dune_brood_nephilim_creates_sand_tokens_equal_to_your_lands() {
    let mut e = lk::game(
        SEED,
        &[dune_brood_nephilim(), plains(), forest(), swamp()],
        &[mountain(), mountain()],
        &[],
        &[],
    );
    let nephilim = lk::obj(&e, lk::P0, dune_brood_nephilim());

    lk::attack(&mut e, &[nephilim]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 17);
    let sands: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| {
            e.state().object(*id).is_some_and(|o| {
                o.controller == lk::P0
                    && o.token.is_some()
                    && o.characteristics()
                        .subtypes
                        .contains(subtypes::creature::SAND)
            })
        })
        .collect();
    assert_eq!(sands.len(), 3, "3 lands you control -> 3 Sand tokens");
    for tok in sands {
        assert_eq!(pt(&e, tok), (1, 1));
        assert!(
            e.state()
                .object(tok)
                .unwrap()
                .characteristics()
                .colors
                .is_empty(),
            "Sand tokens are colorless"
        );
    }
}
