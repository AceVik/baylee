//! Behavioral Oracle tests for Wave 29 `BecomesTargetEx` artifacts:
//! Amulet of Safekeeping.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn aim_player(e: &mut Engine<RegistryLookup>, target: PlayerId) {
    let Pending::ChooseTargets { player, .. } = *e.pending() else {
        panic!("expected ChooseTargets, got {:?}", e.pending());
    };
    e.apply(
        player,
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![target],
        },
    )
    .unwrap();
}

#[test]
fn amulet_of_safekeeping_taxes_opponent_targeting_you_and_ignores_self_target() {
    // Part 1: Opponent targets you and declines/cannot pay {1} -> spell is countered.
    let mut e = Duel::new(29_201, plains())
        .battlefield(
            0,
            &[
                card_index("98709d61-4da4-4d3a-a654-bb2a7a0edb6b"),
                index::MOUNTAIN,
            ],
        )
        .battlefield(1, &[index::MOUNTAIN, index::MOUNTAIN])
        .hand(0, &[index::SHOCK])
        .hand(1, &[index::SHOCK])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P0);

    // Own spell targeting yourself does NOT trigger Amulet of Safekeeping.
    cast_from_hand(&mut e, P0, index::SHOCK);
    aim_player(&mut e, P0);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(life_of(&e, P0), 18);

    // Opponent casts Shock targeting P0 and declines to pay {1} -> countered!
    reach_their_main_phase(&mut e, P1);
    let land1 = on_battlefield(&e, P1, index::MOUNTAIN).unwrap();
    e.apply(
        P1,
        PlayerAction::ActivateAbility {
            source: land1,
            ability_index: 0,
        },
    )
    .unwrap();
    let shock = in_hand(&e, P1, index::SHOCK).unwrap();
    e.apply(P1, PlayerAction::CastSpell { card: shock })
        .unwrap();
    aim_player(&mut e, P0);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::YesNo { .. }) || stack_is_empty(eng)
    });
    assert!(matches!(e.pending(), Pending::YesNo { player, .. } if *player == P1));
    e.apply(P1, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(life_of(&e, P0), 18, "unpaid tax counters opponent Shock");
}
