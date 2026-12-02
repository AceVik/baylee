//! `cards/2005/src/bok/in_the_web_of_war.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn in_the_web_of_war() -> CardIndex {
    card_index("9629e6b7-75e1-4447-bf20-4d4a43d6f60a")
}

/// `In the Web of War` ({3}{R}{R}, Enchantment):
/// Creatures entering under your control get `+2/+0` and haste until end of
/// turn (opponent's creatures ignored), and buff expires next turn.
#[test]
fn in_the_web_of_war_pumps_and_hastens_your_entering_creatures_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[in_the_web_of_war(), forest(), forest()])
        .battlefield(1, &[forest(), forest()])
        .hand(0, &[grizzly_bears()])
        .hand(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, grizzly_bears());
    pass_until(&mut engine, stack_is_empty);

    let p0_bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    assert_eq!(pt(&engine, p0_bears), (4, 2));
    assert!(keywords(&engine, p0_bears).contains(KeywordSet::HASTE));

    // Attacks immediately with haste!
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(p0_bears, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(life_of(&engine, p1), 16);

    // P1 casts Grizzly Bears on P1's main phase -> remains 2/2, while P0's Bears reverted to 2/2.
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, p0_bears), (2, 2));
    cast_from_hand(&mut engine, p1, grizzly_bears());
    pass_until(&mut engine, stack_is_empty);
    let p1_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    assert_eq!(pt(&engine, p1_bears), (2, 2));
    assert!(!keywords(&engine, p1_bears).contains(KeywordSet::HASTE));
}
