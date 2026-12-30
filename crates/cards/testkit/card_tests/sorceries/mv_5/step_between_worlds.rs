#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_first_hand_waits_for_the_other_shuffle_choice() {
    let spell = index::STEP_BETWEEN_WORLDS;
    let mut e = lk::game_at(
        RULES_REVISION,
        SEED,
        &[],
        &[index::HILL_GIANT],
        &[spell, swamp()],
        &[island()],
    );
    let kept = in_hand(&e, P0, swamp()).unwrap();
    let giant = lk::obj(&e, P1, index::HILL_GIANT);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
    cast_with_floating(&mut e, P0, spell);
    lk::go_on(&mut e);
    e.apply(P0, PlayerAction::ChooseMode(0)).unwrap();
    assert!(matches!(e.pending(),Pending::ChooseCastMode{player,..} if *player==P1));
    assert_eq!(lk::zone_of(&e, kept), Zone::Hand);
    assert_eq!(lk::cards_in_hand(&e, P0), 1);
    e.apply(P1, PlayerAction::ChooseMode(1)).unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::cards_in_hand(&e, P0), 7);
    assert_eq!(lk::zone_of(&e, giant), Zone::Battlefield);
}
