//! `cards/2004/src/chk/field_of_reality.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn field_of_reality() -> CardIndex {
    card_index("4e16f537-8c36-4bd5-9ae6-0877ccfd983e")
}

/// `Field of Reality` ({2}{U}, Enchantment — Aura):
/// Enchanted creature cannot be blocked by Spirits (allowing non-Spirit blockers)
/// and `{1}{U}` returns this Aura to hand, lifting the evasion.
#[test]
fn field_of_reality_blocks_spirit_blockers_and_bounces() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                island(),
                grizzly_bears(),
            ],
        )
        .battlefield(1, &[thunder_spirit(), llanowar_elves()])
        .hand(0, &[field_of_reality()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let spirit = on_battlefield(&engine, p1, thunder_spirit()).unwrap();
    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();

    let islands = all_on_battlefield(&engine, p0, island());
    tap_mana_where(&mut engine, p0, |id| islands[..3].contains(&id));
    cast_with_floating(&mut engine, p0, field_of_reality());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p1),
    );
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(spirit, bears)],
                },
            )
            .is_err(),
        "Spirit cannot block creature enchanted with Field of Reality"
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(elves, bears)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());

    // Bounce Field of Reality to hand with {1}{U}.
    let islands = all_on_battlefield(&engine, p0, island());
    tap_mana_where(&mut engine, p0, |id| id == islands[3] || id == islands[4]);
    activate(&mut engine, p0, field_of_reality(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_hand(&engine, p0, field_of_reality()).is_some());
}
