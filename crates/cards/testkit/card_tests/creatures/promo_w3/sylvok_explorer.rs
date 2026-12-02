//! `cards/creatures/promo_w3/sylvok_explorer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn sylvok_explorer() -> CardIndex {
    card_index("cf7371c8-2fd8-4e70-abde-27495af85011")
}

/// Sylvok Explorer ({1}{G} 1/1 Human Druid):
/// "{T}: Add one mana of any color that a land an opponent controls could
/// produce."
#[test]
fn sylvok_explorer_reads_only_opponents_lands_for_mana_colors() {
    // Own Forest does not count when opponent controls no lands.
    let mut e_empty = lk::game(SEED, &[sylvok_explorer(), forest()], &[], &[], &[]);
    let explorer = lk::obj(&e_empty, lk::P0, sylvok_explorer());
    assert_eq!(pt(&e_empty, explorer), (1, 1));
    e_empty
        .apply(
            lk::P0,
            PlayerAction::ActivateAbility {
                source: explorer,
                ability_index: 0,
            },
        )
        .unwrap();
    lk::settle(&mut e_empty);
    assert_eq!(
        lk::pool_total(&e_empty, lk::P0),
        0,
        "own Forest cannot supply colors for Sylvok Explorer"
    );

    // Opponent controls Swamp + Island -> offers Black and Blue (not Green).
    let mut e = lk::game(
        SEED,
        &[sylvok_explorer(), forest()],
        &[swamp(), island()],
        &[],
        &[],
    );
    let explorer2 = lk::obj(&e, lk::P0, sylvok_explorer());
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: explorer2,
            ability_index: 0,
        },
    )
    .unwrap();
    let Pending::ChooseColor { player, options } = e.pending().clone() else {
        panic!("expected ChooseColor prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&ManaColor::Black));
    assert!(options.contains(&ManaColor::Blue));
    assert!(
        !options.contains(&ManaColor::Green),
        "your own Forest is not an opponent's land"
    );
    e.apply(player, PlayerAction::ChooseColor(ManaColor::Blue))
        .unwrap();
    lk::settle(&mut e);

    assert!(lk::tapped(&e, explorer2));
    assert_eq!(lk::pool_of(&e, lk::P0, ManaColor::Blue), 1);
    assert_eq!(lk::pool_total(&e, lk::P0), 1);
}
