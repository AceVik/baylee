//! Necrogen Communion: toxic 2 for the enchanted creature, which comes back
//! when it dies.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ff58459a-0015-4012-86c0-580da4e02676")
}

#[test]
fn the_creature_poisons_and_returns_once() {
    let hand = [card(), index::SHOCK];
    let mut e = kit::game_now(SEED, &[index::GRIZZLY_BEARS], &[], &hand, &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    kit::cast_at(&mut e, P0, card(), &[bears], &[]);
    kit::attack(&mut e, &[bears]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 18);
    assert_eq!(e.state().players[1].poison, 2);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, index::SHOCK, &[bears], &[]);
    let back = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    assert_eq!(kit::zone_of(&e, back), Zone::Battlefield);
    assert!(
        on_battlefield(&e, P0, card()).is_none(),
        "the Aura stays in the graveyard"
    );
}
