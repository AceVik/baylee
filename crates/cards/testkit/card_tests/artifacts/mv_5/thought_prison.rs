//! Thought Prison: a color or a mana value in common with the imprisoned card
//! hurts.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("da1ea03f-747f-46c9-8ff5-7e85996df804")
}

/// "Choose a nonland card from it and exile that card. Whenever a player casts
/// a spell that shares a color or mana value with the exiled card, this
/// artifact deals 2 damage to that player."
#[test]
fn a_shared_color_or_mana_value_costs_two() {
    let hand = [
        card(),
        index::LLANOWAR_ELVES,
        index::WHITE_KNIGHT,
        index::SOL_RING,
    ];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[index::GRIZZLY_BEARS]);
    let taken = in_hand(&e, P1, index::GRIZZLY_BEARS).expect("in hand");
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChoosePlayer { .. })
    });
    kit::aim_player(&mut e, P1);
    kit::resolve_with(&mut e, &[taken]);
    assert_eq!(kit::zone_of(&e, taken), Zone::Exile);
    let mut life = kit::life(&e, P0);
    for (spell, damage) in [
        (index::SOL_RING, 0),
        (index::LLANOWAR_ELVES, 2),
        (index::WHITE_KNIGHT, 2),
    ] {
        kit::cast_at(&mut e, P0, spell, &[], &[]);
        assert_eq!(kit::life(&e, P0), life - damage, "{spell:?}");
        life -= damage;
    }
}
