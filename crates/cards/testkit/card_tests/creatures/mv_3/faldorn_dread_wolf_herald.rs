//! `faldorn_dread_wolf_herald.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// A land played from exile and a spell cast from there each bring a Wolf.
#[test]
fn a_land_and_a_spell_from_exile_each_bring_a_wolf() {
    let faldorn = card_index("d8e6294d-51cc-44ff-8bc6-b0a168e4f423");
    let (forest, bears) = (index::FOREST, index::GRIZZLY_BEARS);
    for top in [forest, bears] {
        let mut e = lk::game_now(SEED, &[faldorn], &[], &[bears, top], &[]);
        let card = lk::put_on_top(&mut e, P0, top);
        lk::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
        activate(&mut e, P0, faldorn, 2);
        lk::finish_announcing(&mut e, &[], &[], &[]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, card), Zone::Exile);
        if top == forest {
            e.apply(P0, PlayerAction::PlayLand { card }).unwrap();
        } else {
            lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
            lk::cast_card(&mut e, P0, card, &[], &[], &[]);
        }
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, card), Zone::Battlefield);
        assert_eq!(lk::token_names(&e, P0), ["Wolf"]);
    }
}
