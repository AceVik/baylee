//! `cards/creatures/artifacts/mv_11/metalwork_colossus.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn metalwork_colossus() -> CardIndex {
    card_index("64ffe529-ba53-48ec-8af1-b046fbd1f0cc")
}

/// "This spell costs {X} less to cast, where X is the total mana value of
/// noncreature artifacts you control." Ours: Millstone (2) and Bonesplitter
/// (1) make 3; Steel Wall (3) is an artifact creature, and their Millstone
/// is not ours. {11} - 3 = {8}.
#[test]
fn metalwork_colossus_costs_less_by_the_mana_value_of_your_noncreature_artifacts() {
    let mut e = lk::game(
        SEED,
        &[index::MILLSTONE, index::BONESPLITTER, index::STEEL_WALL],
        &[index::MILLSTONE],
        &[metalwork_colossus()],
        &[],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 7)]);
    assert!(
        !lk::castable(&e, lk::P0, metalwork_colossus()),
        "seven is not enough: neither the Wall nor their Millstone counts"
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    assert!(lk::castable(&e, lk::P0, metalwork_colossus()), "eight is");
    cast_with_floating(&mut e, lk::P0, metalwork_colossus());
    lk::settle(&mut e);
    assert!(on_battlefield(&e, lk::P0, metalwork_colossus()).is_some());
    assert_eq!(lk::pool_total(&e, lk::P0), 0, "it cost exactly {{8}}");
}

/// "Sacrifice two artifacts: Return this card from your graveyard to your
/// hand." Not offered on the battlefield, nor from the graveyard with one
/// artifact to sacrifice; with two, both go and the Colossus comes back.
#[test]
fn metalwork_colossus_returns_from_the_graveyard_for_two_artifacts() {
    let mut e = lk::game(
        SEED,
        &[metalwork_colossus(), index::MILLSTONE],
        &[index::BONESPLITTER],
        &[],
        &[],
    );
    assert!(
        !lk::offered(&e, metalwork_colossus(), lk::P0, 1),
        "the ability works only from the graveyard"
    );
    let colossus = lk::obj(&e, lk::P0, metalwork_colossus());
    bury(&mut e, &[colossus]);
    e.refresh_offer();
    assert!(in_graveyard(&e, lk::P0, metalwork_colossus()).is_some());
    assert!(
        !lk::offered(&e, metalwork_colossus(), lk::P0, 1),
        "one artifact of ours (their Bonesplitter is not) cannot pay for two"
    );

    let mut e = lk::game(
        SEED,
        &[
            metalwork_colossus(),
            index::MILLSTONE,
            index::BONESPLITTER,
            index::GRIZZLY_BEARS,
        ],
        &[],
        &[],
        &[],
    );
    let colossus = lk::obj(&e, lk::P0, metalwork_colossus());
    let millstone = lk::obj(&e, lk::P0, index::MILLSTONE);
    let bonesplitter = lk::obj(&e, lk::P0, index::BONESPLITTER);
    bury(&mut e, &[colossus]);
    e.refresh_offer();
    activate(&mut e, lk::P0, metalwork_colossus(), 1);
    for _ in 0..4 {
        let Pending::ChooseCards {
            player,
            options,
            max,
            ..
        } = e.pending().clone()
        else {
            break;
        };
        assert!(
            !options
                .iter()
                .any(|o| lk::zone_of(&e, *o) != Zone::Battlefield),
            "only permanents are sacrificed: {options:?}"
        );
        assert!(
            !options.contains(&lk::obj(&e, lk::P0, index::GRIZZLY_BEARS)),
            "a creature that is no artifact is not offered: {options:?}"
        );
        let picks: Vec<ObjectId> = [millstone, bonesplitter]
            .into_iter()
            .filter(|p| options.contains(p))
            .take(usize::from(max))
            .collect();
        e.apply(player, PlayerAction::ChooseObjects { objects: picks })
            .unwrap();
    }
    lk::settle(&mut e);
    assert!(
        in_hand(&e, lk::P0, metalwork_colossus()).is_some(),
        "back in our hand"
    );
    assert!(
        in_graveyard(&e, lk::P0, index::MILLSTONE).is_some()
            && in_graveyard(&e, lk::P0, index::BONESPLITTER).is_some(),
        "both artifacts were sacrificed"
    );
    assert!(on_battlefield(&e, lk::P0, index::GRIZZLY_BEARS).is_some());
}
