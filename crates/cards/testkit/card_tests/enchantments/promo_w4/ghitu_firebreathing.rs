//! Behavioral test for `cards/enchantments/auras/mv_2/ghitu_firebreathing.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ghitu_firebreathing() -> CardIndex {
    card_index("893cdd4f-0b22-4ddc-98a3-5d202564ffa5")
}

#[test]
fn ghitu_firebreathing_has_flash_firebreathing_and_bounce_to_owners_hand() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                grizzly_bears(),
            ],
        )
        .hand(0, &[ghitu_firebreathing()])
        .start();
    keep_mulligans(&mut engine);

    // Flash: cast Ghitu Firebreathing on P1's turn targeting P0's Grizzly Bears.
    next_turn_main(&mut engine, p1);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let aura = cast_aura_on(&mut engine, p0, ghitu_firebreathing(), bears);

    // Back on P0's turn: activate {R} (ability 1) twice to pump +2/+0 until end of turn.
    next_turn_main(&mut engine, p0);
    for _ in 0..2 {
        tap_mana_where(&mut engine, p0, |o| !is_tapped(&engine, o.id));
        engine
            .apply(
                p0,
                PlayerAction::ActivateAbility {
                    source: aura,
                    ability_index: 1,
                },
            )
            .unwrap();
        pass_until(&mut engine, stack_is_empty);
    }
    assert_eq!(pt(&engine, bears), (4, 2));

    // Activate {R} (ability 2) to return Ghitu Firebreathing to P0's hand.
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: aura,
                ability_index: 2,
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_hand(&engine, p0, ghitu_firebreathing()).is_some());
    assert!(on_battlefield(&engine, p0, ghitu_firebreathing()).is_none());
}
