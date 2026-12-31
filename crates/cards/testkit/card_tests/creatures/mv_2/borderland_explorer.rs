#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn both_players_choose_discards_before_the_first_search() {
    let mut e = lk::game_at(
        RULES_REVISION,
        SEED,
        &[],
        &[],
        &[index::BORDERLAND_EXPLORER, island()],
        &[swamp()],
    );
    let card = in_hand(&e, P0, island()).unwrap();
    lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P0, index::BORDERLAND_EXPLORER);
    assert_eq!(lk::card_choice(&mut e).0, P0);
    lk::choose(&mut e, &[card]);
    assert!(matches!(e.pending(),Pending::ChooseCards{player,..} if *player==P1));
    assert_eq!(lk::zone_of(&e, card), Zone::Hand);
    lk::choose(&mut e, &[]);
    lk::go_on(&mut e);
    assert!(matches!(e.pending(),Pending::YesNo{player,..} if *player==P0));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, card), Zone::Graveyard);
    assert!(in_hand(&e, P1, swamp()).is_some());
}
