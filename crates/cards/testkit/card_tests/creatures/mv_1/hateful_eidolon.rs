//! Hateful Eidolon: a card for each of your Auras that was on a dead
//! creature.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a3b39590-34b7-4fd0-877f-748e6df30e88")
}

/// "Whenever an enchanted creature dies, draw a card for each Aura you
/// controlled that was attached to it."
#[test]
fn only_your_auras_draw() {
    let (bears, holy) = (index::GRIZZLY_BEARS, index::HOLY_STRENGTH);
    let mut e = kit::game_now(SEED, &[card()], &[bears, bears], &[holy, holy], &[holy]);
    let both = all_on_battlefield(&e, P1, bears);
    let (host, plain) = (both[0], both[1]);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    kit::cast_at(&mut e, P0, holy, &[host], &[]);
    kit::cast_at(&mut e, P0, holy, &[host], &[]);
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P1, holy, &[host], &[]);
    let (mine, theirs) = (kit::cards_in_hand(&e, P0), kit::cards_in_hand(&e, P1));
    kill(&mut e, plain);
    assert_eq!(kit::cards_in_hand(&e, P0), mine, "it wasn't enchanted");
    kill(&mut e, host);
    assert_eq!(
        kit::cards_in_hand(&e, P0),
        mine + 2,
        "two of the three Auras are yours"
    );
    assert_eq!(kit::cards_in_hand(&e, P1), theirs);
}
