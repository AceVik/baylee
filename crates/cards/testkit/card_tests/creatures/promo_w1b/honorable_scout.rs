//! `crates/cards/sets/2001/src/pls/honorable_scout.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn honorable_scout() -> CardIndex {
    card_index("16345f75-f33e-4a31-adb1-d3563358fcec")
}

/// Honorable Scout ({W} 1/1 Human Soldier Scout):
/// "When this creature enters, you gain 2 life for each black and/or red
/// creature target opponent controls."
#[test]
fn honorable_scout_gains_two_life_per_black_or_red_creature_target_opponent_controls() {
    // Opponent controls 3 qualifying creatures: Scathe Zombies (B), Goblin Piker (R),
    // and Cinder Shade (B/R — counted once, not twice), plus Grizzly Bears (G — excluded).
    // P0 also controls a black Scathe Zombies (yours — excluded).
    let mut e = lk::game(
        SEED,
        &[index::SCATHE_ZOMBIES],
        &[
            index::SCATHE_ZOMBIES,
            index::GOBLIN_PIKER,
            index::CINDER_SHADE,
            index::GRIZZLY_BEARS,
        ],
        &[honorable_scout()],
        &[],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut e, lk::P0, honorable_scout());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });

    let Pending::ChooseTargets {
        player,
        player_options,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, lk::P0);
    assert_eq!(
        player_options,
        vec![lk::P1],
        "must target an opponent, never yourself"
    );

    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);

    assert!(on_battlefield(&e, lk::P0, honorable_scout()).is_some());
    assert_eq!(
        lk::life(&e, lk::P0),
        26,
        "2 life x 3 black/red creatures target opponent controls = +6 life"
    );
}
