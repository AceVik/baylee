//! `cards/2006/src/dis/weight_of_spires.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "722324de-3e77-4a22-aa07-7f8a21be76c2"
fn weight_of_spires() -> CardIndex {
    card_index("722324de-3e77-4a22-aa07-7f8a21be76c2")
}

/// Weight of Spires ({R}): deals damage to target creature equal to the number
/// of nonbasic lands its controller controls, ignoring basic lands and the
/// caster's own nonbasic lands.
#[test]
fn weight_of_spires_counts_only_target_controllers_nonbasic_lands() {
    let mut engine = lk::game(
        SEED,
        &[index::TUNDRA],
        &[
            index::TUNDRA,
            index::SUNKEN_HOLLOW,
            index::FOREST,
            index::ISLAND,
            index::OBSIANUS_GOLEM,
        ],
        &[weight_of_spires()],
        &[],
    );
    let golem = lk::obj(&engine, P1, index::OBSIANUS_GOLEM);

    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, P0, weight_of_spires(), &[golem], &[]);

    assert_eq!(
        lk::damage_on(&engine, golem),
        2,
        "only P1's two nonbasic lands count (Tundra and Sunken Hollow)"
    );
}
