//! `crates/cards/sets/2005/src/psok/ghost_lit_raider.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn ghost_lit_raider() -> CardIndex {
    card_index("3d772c44-a756-406d-a83f-f671a81513b0")
}

/// Ghost-Lit Raider ({2}{R} 2/1 Spirit):
/// "{2}{R}, {T}: This creature deals 2 damage to target creature."
/// "Channel — {3}{R}, Discard this card: It deals 4 damage to target creature."
#[test]
fn ghost_lit_raider_pings_for_2_on_battlefield_and_channels_for_4_from_hand() {
    let mut e = lk::game(
        SEED,
        &[ghost_lit_raider()],
        &[index::GRIZZLY_BEARS, index::LEATHERBACK_BALOTH],
        &[ghost_lit_raider()],
        &[],
    );
    let board_raider = lk::obj(&e, lk::P0, ghost_lit_raider());
    let hand_raider = in_hand(&e, lk::P0, ghost_lit_raider()).unwrap();
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let baloth = lk::obj(&e, lk::P1, index::LEATHERBACK_BALOTH);

    // Ability 0 on battlefield: {2}{R}, {T} deals 2 damage to target creature (kills 2/2 Bears).
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: board_raider,
            ability_index: 0,
        },
    )
    .unwrap();
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);
    assert!(lk::tapped(&e, board_raider));
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);

    // Ability 1 (Channel from hand): {3}{R}, Discard deals 4 damage to 4/5 Baloth.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 3)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: hand_raider,
            ability_index: 1,
        },
    )
    .unwrap();
    lk::aim(&mut e, &[baloth], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, hand_raider), Zone::Graveyard);
    assert_eq!(lk::damage_on(&e, baloth), 4);
}
