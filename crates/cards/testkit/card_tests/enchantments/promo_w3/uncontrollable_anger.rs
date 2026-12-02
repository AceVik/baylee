//! `cards/2004/src/chk/uncontrollable_anger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn uncontrollable_anger() -> CardIndex {
    card_index("6e3befe3-38c1-42d1-8825-c40eb0c6adec")
}

/// `Uncontrollable Anger` ({2}{R}{R}, Flash Enchantment — Aura):
/// Can be flashed during opponent's first main / beginning of combat, grants
/// `+2/+2`, and forces enchanted creature to attack each combat if able.
#[test]
fn uncontrollable_anger_flashes_pumps_and_forces_attacks() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                earth_elemental(),
            ],
        )
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[uncontrollable_anger()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let p0_elem = on_battlefield(&engine, p0, earth_elemental()).unwrap();
    let p1_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();

    // P1 passes first main -> P0 receives priority in Beginning of Combat and flashes Uncontrollable Anger!
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    cast_from_hand(&mut engine, p0, uncontrollable_anger());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p1_bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, p1_bears), (4, 4));
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    assert!(
        engine
            .apply(p1, PlayerAction::DeclareAttackers { attackers: vec![] })
            .is_err(),
        "enchanted Bears must attack each combat if able"
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(p1_bears, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareBlockers {
                blockers: vec![(p0_elem, p1_bears)],
            },
        )
        .unwrap();
    legends_kit::through_combat(&mut engine);
    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
}
