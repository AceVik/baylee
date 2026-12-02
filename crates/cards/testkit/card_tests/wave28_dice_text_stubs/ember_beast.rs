//! Ember Beast ({2}{R}, 3/4 Beast) — can't attack or block alone.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

#[test]
fn ember_beast_casts_and_cannot_attack_or_block_alone_but_fights_in_pairs() {
    let mut e = Duel::new(2801, forest())
        .battlefield(0, &[mountain(), forest(), forest(), index::GRIZZLY_BEARS])
        .hand(0, &[index::EMBER_BEAST])
        .battlefield(1, &[index::EMBER_BEAST, index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    cast_from_hand(&mut e, P0, index::EMBER_BEAST);
    pass_until(&mut e, stack_is_empty);

    let my_beast = on_battlefield(&e, P0, index::EMBER_BEAST).unwrap();
    assert_eq!(pt(&e, my_beast), (3, 4));

    // Next P0 combat so my_beast has no summoning sickness:
    reach_their_main_phase(&mut e, P1);
    let turn = e.state().turn.number;
    pass_until(&mut e, |e| {
        e.state().turn.number > turn
            && e.state().turn.active == P0
            && matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let my_bear = on_battlefield(&e, P0, index::GRIZZLY_BEARS).unwrap();
    let their_beast = on_battlefield(&e, P1, index::EMBER_BEAST).unwrap();
    let their_bear = on_battlefield(&e, P1, index::GRIZZLY_BEARS).unwrap();

    // Attacking alone with Ember Beast is illegal:
    assert!(
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(my_beast, Defender::Player(P1))],
            },
        )
        .is_err()
    );
    // Attacking alongside Grizzly Bears is legal:
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (my_beast, Defender::Player(P1)),
                (my_bear, Defender::Player(P1)),
            ],
        },
    )
    .unwrap();

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    // Blocking alone with P1's Ember Beast is illegal:
    assert!(
        e.apply(
            P1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(their_beast, my_beast)],
            },
        )
        .is_err()
    );
    // Blocking together with Grizzly Bears is legal:
    e.apply(
        P1,
        PlayerAction::DeclareBlockers {
            blockers: vec![(their_beast, my_beast), (their_bear, my_bear)],
        },
    )
    .unwrap();
}
