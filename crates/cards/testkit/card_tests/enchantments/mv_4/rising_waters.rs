//! Rising Waters: lands stay tapped, but for one each upkeep.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn rising_waters() -> CardIndex {
    card_index("d4cbf380-1a05-48ea-9187-de931b00866d")
}

/// Player 1's tapped lands stay tapped through their untap step, their
/// creature untaps, and at their upkeep they untap one land of their own.
#[test]
fn rising_waters_lets_each_player_untap_one_land_in_their_upkeep() {
    let mut e = kit::game_now(
        SEED,
        &[rising_waters(), index::ISLAND],
        &[index::MOUNTAIN, index::SWAMP, index::HILL_GIANT],
        &[],
        &[],
    );
    let mine = kit::obj(&e, P0, index::ISLAND);
    let mountain = kit::obj(&e, P1, index::MOUNTAIN);
    let swamp = kit::obj(&e, P1, index::SWAMP);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    for id in [mine, mountain, swamp, giant] {
        let state = e.dev_state_mut(P0).expect("a dev game");
        state
            .object_mut(id)
            .expect("on the battlefield")
            .status
            .insert(Status::TAPPED);
    }

    let (player, offer) = kit::card_choice(&mut e);
    assert_eq!((player, e.state().turn.active), (P1, P1), "that player's");
    assert!(kit::tapped(&e, mountain) && kit::tapped(&e, swamp));
    assert!(!kit::tapped(&e, giant), "only lands are held");
    assert!(offer.contains(&mountain) && offer.contains(&swamp));
    assert!(!offer.contains(&mine) && !offer.contains(&giant));

    kit::choose(&mut e, &[swamp]);
    kit::settle(&mut e);
    assert!(!kit::tapped(&e, swamp));
    assert!(kit::tapped(&e, mountain) && kit::tapped(&e, mine));
}
