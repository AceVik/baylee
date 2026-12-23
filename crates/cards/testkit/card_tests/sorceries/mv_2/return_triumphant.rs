//! Return Triumphant: a small creature comes back with a Young Hero Role.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a4814615-ffa2-4692-86bc-3a1b7fc2acc8")
}

/// "Return target creature card with mana value 3 or less from your graveyard
/// to the battlefield. Create a Young Hero Role token attached to it."
#[test]
fn a_small_creature_returns_and_wears_the_role() {
    let (bears, wurm) = (index::GRIZZLY_BEARS, index::CRAW_WURM);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), bears, wurm], &[bears]);
    let hero = kit::into_graveyard(&mut e, P0, bears);
    kit::into_graveyard(&mut e, P0, wurm);
    kit::into_graveyard(&mut e, P1, bears);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("a target was expected, got {:?}", e.pending())
    };
    assert_eq!(
        options.as_slice(),
        [hero],
        "mana value 3 or less, and yours"
    );
    kit::aim(&mut e, &[hero], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, hero), Zone::Battlefield);
    let worn: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| e.state().object(*id).unwrap().attached_to == Some(hero))
        .collect();
    assert_eq!(worn.len(), 1);
    assert!(!e.state().object(worn[0]).unwrap().is_card(), "a token");

    // "Whenever this creature attacks, if its toughness is 3 or less, put a
    // +1/+1 counter on it."
    kit::next_main(&mut e, P0);
    kit::attack(&mut e, &[hero]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, hero), (3, 3));
}
