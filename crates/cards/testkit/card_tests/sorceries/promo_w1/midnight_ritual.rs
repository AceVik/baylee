//! `crates/cards/sets/1999/src/mmq/midnight_ritual.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::color::Color;
use baylee_core::generated::{index, subtypes};

fn midnight_ritual() -> CardIndex {
    card_index("389ad507-8a14-4856-8d19-c90e3104aca8")
}

/// Midnight Ritual ({X}{2}{B}) exiles X target creature cards from your own
/// graveyard (excluding noncreatures and opponents' graveyards) and creates a
/// 2/2 black Zombie creature token for each card exiled this way.
#[test]
fn midnight_ritual_exiles_x_creature_cards_from_your_graveyard_and_creates_zombies() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4021, forest())
        .battlefield(0, &[swamp(); 5])
        .hand(
            0,
            &[
                midnight_ritual(),
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
                plains(),
            ],
        )
        .hand(1, &[wild_elephant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gy_bears = hand_to_graveyard(&mut engine, p0, index::GRIZZLY_BEARS);
    let gy_giant = hand_to_graveyard(&mut engine, p0, index::HILL_GIANT);
    let gy_plains = hand_to_graveyard(&mut engine, p0, plains());
    let p1_gy_elephant = hand_to_graveyard(&mut engine, p1, wild_elephant());

    cast_from_hand(&mut engine, p0, midnight_ritual());
    let Pending::ChooseNumber { player, max, .. } = engine.pending().clone() else {
        panic!("expected X choice, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!(
        max, 2,
        "only two creature cards in P0's graveyard can be targeted"
    );
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();

    let Pending::ChooseTargets {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (2, 2));
    assert_eq!(options.len(), 2);
    assert!(options.contains(&gy_bears));
    assert!(options.contains(&gy_giant));
    assert!(!options.contains(&gy_plains), "noncreature card excluded");
    assert!(
        !options.contains(&p1_gy_elephant),
        "opponent's graveyard creature excluded"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![gy_bears, gy_giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(exiled(&engine, p0, index::GRIZZLY_BEARS), 1);
    assert_eq!(exiled(&engine, p0, index::HILL_GIANT), 1);
    assert!(in_graveyard(&engine, p0, plains()).is_some());
    assert!(in_graveyard(&engine, p1, wild_elephant()).is_some());

    let zombies = tokens_of(&engine, p0);
    assert_eq!(zombies.len(), 2, "two 2/2 black Zombie tokens created");
    for zombie in zombies {
        assert_eq!(pt(&engine, zombie), (2, 2));
        let chars = engine
            .state()
            .object(zombie)
            .expect("token exists")
            .characteristics();
        assert!(chars.colors.contains(Color::Black));
        assert!(chars.types.contains(TypeSet::CREATURE));
        assert!(chars.subtypes.contains(&subtypes::creature::ZOMBIE));
    }
    assert!(in_graveyard(&engine, p0, midnight_ritual()).is_some());
}
