//! `cards/instants/promo_w2b/angel_s_grace.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn angel_s_grace() -> CardIndex {
    card_index("66ca8a60-e028-4a5f-8177-860b888cb9d1")
}

#[test]
fn angel_s_grace_split_second_blocks_responses_and_floors_damage_at_one() {
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[])
        .battlefield(1, &[index::PRODIGAL_SORCERER])
        .hand(0, &[angel_s_grace(), lightning_bolt(), lightning_bolt()])
        .hand(1, &[shock()])
        .life(0, 3)
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, lk::P0);

    let shock_id = in_hand(&engine, lk::P1, shock()).unwrap();
    let prodigal = lk::obj(&engine, lk::P1, index::PRODIGAL_SORCERER);

    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut engine, lk::P0, angel_s_grace());

    // While Angel's Grace (Split second) is on the stack, P1 cannot cast spells or use non-mana abilities.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P1)
    });
    lk::float(&mut engine, lk::P1, &[(ManaColor::Red, 1)]);
    assert!(!lk::castable(&engine, lk::P1, shock_id));
    assert!(kit::offered(&engine, prodigal).is_empty());

    lk::settle(&mut engine);

    // Damage that would reduce P0's life below 1 reduces it to 1 instead.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, lk::P0, lightning_bolt(), &[], &[lk::P0]);
    assert_eq!(lk::life(&engine, lk::P0), 1);
    assert!(!engine.state().players[0].has_lost());

    // Effect expires at cleanup -> Lightning Bolt next turn drops P0 below 1 and ends game.
    kit::walk_to_next_own_main(&mut engine, lk::P0);
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, lk::P0, lightning_bolt());
    lk::aim(&mut engine, &[], &[lk::P0]);
    pass_until(&mut engine, |e| {
        e.state().players[0].has_lost() || matches!(e.pending(), Pending::GameOver(_))
    });
    assert!(engine.state().players[0].has_lost());
}

#[test]
fn angel_s_grace_prevents_losing_at_zero_or_less_life_until_eot() {
    let spoils_of_the_vault = card_index("ef86f861-1fdf-4be0-9497-8adc064af3de");
    let mut engine = Duel::new(SEED, swamp())
        .hand(
            0,
            &[
                angel_s_grace(),
                spoils_of_the_vault,
                forest(),
                island(),
                mountain(),
                plains(),
            ],
        )
        .life(0, 2)
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, lk::P0);
    kit::replace_library(
        &mut engine,
        lk::P0,
        &[forest(), island(), mountain(), plains()],
    );

    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut engine, lk::P0, angel_s_grace());
    lk::settle(&mut engine);

    // Lose 4 life via Spoils of the Vault -> life goes to -2, yet P0 does not lose this turn!
    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 1)]);
    cast_with_floating(&mut engine, lk::P0, spoils_of_the_vault);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCardName { .. })
    });
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseCardName {
                card: grizzly_bears(),
                face: 0,
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(lk::life(&engine, lk::P0), -2);
    assert!(!engine.state().players[0].has_lost());
    assert!(!matches!(engine.pending(), Pending::GameOver(_)));

    // Once the turn ends and Angel's Grace wears off, P0 loses due to <= 0 life.
    pass_until(&mut engine, |e| {
        e.state().players[0].has_lost() || matches!(e.pending(), Pending::GameOver(_))
    });
    assert!(engine.state().players[0].has_lost());
}
