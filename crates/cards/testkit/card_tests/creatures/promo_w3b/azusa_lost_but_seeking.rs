//! `crates/cards/sets/2004/src/chk/azusa_lost_but_seeking.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn azusa_lost_but_seeking() -> CardIndex {
    card_index("6c2c8bf3-9bf8-4a86-89d3-3bb36260dc51")
}

/// Azusa, Lost but Seeking ({2}{G} 1/2 Legendary Human Monk):
/// "You may play two additional lands on each of your turns."
#[test]
fn azusa_lost_but_seeking_grants_two_extra_land_drops_only_to_controller() {
    let mut e = lk::game(
        SEED,
        &[azusa_lost_but_seeking()],
        &[],
        &[forest(), island(), plains(), mountain()],
        &[swamp(), swamp()],
    );
    let azusa = lk::obj(&e, lk::P0, azusa_lost_but_seeking());
    assert!(
        e.state()
            .object(azusa)
            .unwrap()
            .characteristics()
            .supertypes
            .contains(SupertypeSet::LEGENDARY)
    );

    // Controller plays 3 lands (1 normal + 2 extra from Azusa).
    for card in [forest(), island(), plains()] {
        let id = in_hand(&e, lk::P0, card).unwrap();
        e.apply(lk::P0, PlayerAction::PlayLand { card: id })
            .unwrap();
    }
    assert!(on_battlefield(&e, lk::P0, forest()).is_some());
    assert!(on_battlefield(&e, lk::P0, island()).is_some());
    assert!(on_battlefield(&e, lk::P0, plains()).is_some());

    // A 4th land drop in the same turn is illegal.
    let fourth = in_hand(&e, lk::P0, mountain()).unwrap();
    assert!(
        e.apply(lk::P0, PlayerAction::PlayLand { card: fourth })
            .is_err(),
        "Azusa allows 3 lands total, not 4"
    );

    // Opponent is still limited to 1 land per turn.
    reach_their_main_phase(&mut e, lk::P1);
    let opp_swamps = mine(&e, lk::P1, swamp(), Zone::Hand);
    e.apply(
        lk::P1,
        PlayerAction::PlayLand {
            card: opp_swamps[0],
        },
    )
    .unwrap();
    assert!(
        e.apply(
            lk::P1,
            PlayerAction::PlayLand {
                card: opp_swamps[1]
            }
        )
        .is_err(),
        "Azusa grants extra land drops only to its controller"
    );
}
