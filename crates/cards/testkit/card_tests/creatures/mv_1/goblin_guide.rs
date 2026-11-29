//! Oracle scenarios for Goblin Guide.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;
use baylee_engine::event::GameEvent;

#[test]
fn goblin_guide_puts_defending_players_revealed_land_into_their_hand_without_prompt() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut e = Duel::new(SEED, index::PLAINS)
        .battlefield(0, &[index::GOBLIN_GUIDE])
        .hand(1, &[index::MOUNTAIN])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, p0);

    let mountain = hand_to_library_top(&mut e, p1, index::MOUNTAIN);
    let p0_hand_before = e.state().zones.list(ZoneLocation::Hand(p0)).len();
    let p1_hand_before = e.state().zones.list(ZoneLocation::Hand(p1)).len();
    let guide = on_battlefield(&e, p0, index::GOBLIN_GUIDE).expect("Goblin Guide is on board");
    let journal_before = e.journal().entries().len();

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(guide, baylee_core::ids::Defender::Player(p1))],
        },
    )
    .expect("Goblin Guide attacks with haste");

    // Resolve the attack trigger without ever suspending on ChooseCards.
    for _ in 0..16 {
        match e.pending().clone() {
            Pending::Priority { player, .. } => {
                if stack_is_empty(&e) {
                    break;
                }
                e.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseCards { .. } => {
                panic!(
                    "Goblin Guide trigger must not prompt ChooseCards for a mandatory land reveal"
                );
            }
            other => panic!("unexpected pending while resolving Goblin Guide trigger: {other:?}"),
        }
    }

    assert!(stack_is_empty(&e), "Goblin Guide attack trigger resolved");
    let revealed = e.journal().entries()[journal_before..].iter().any(|entry| {
        matches!(
            &entry.event,
            GameEvent::Revealed { player, cards } if *player == p1 && cards.contains(&mountain)
        )
    });
    assert!(revealed, "defending player revealed the top card");
    assert!(
        e.state()
            .zones
            .list(ZoneLocation::Hand(p1))
            .contains(&mountain),
        "revealed land moved into defending player's hand"
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p1)).len(),
        p1_hand_before + 1
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p0)).len(),
        p0_hand_before,
        "controller's hand is untouched"
    );
}

#[test]
fn goblin_guide_leaves_defending_players_nonland_on_top_of_library() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut e = Duel::new(SEED, index::PLAINS)
        .battlefield(0, &[index::GOBLIN_GUIDE])
        .hand(1, &[index::LIGHTNING_BOLT])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, p0);

    let bolt = hand_to_library_top(&mut e, p1, index::LIGHTNING_BOLT);
    let p1_hand_before = e.state().zones.list(ZoneLocation::Hand(p1)).len();
    let guide = on_battlefield(&e, p0, index::GOBLIN_GUIDE).expect("Goblin Guide is on board");
    let journal_before = e.journal().entries().len();

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(guide, baylee_core::ids::Defender::Player(p1))],
        },
    )
    .expect("Goblin Guide attacks with haste");

    for _ in 0..16 {
        match e.pending().clone() {
            Pending::Priority { player, .. } => {
                if stack_is_empty(&e) {
                    break;
                }
                e.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseCards { .. } => {
                panic!("Goblin Guide trigger must not prompt ChooseCards for a nonland reveal");
            }
            other => panic!("unexpected pending while resolving Goblin Guide trigger: {other:?}"),
        }
    }

    assert!(stack_is_empty(&e), "Goblin Guide attack trigger resolved");
    let revealed = e.journal().entries()[journal_before..].iter().any(|entry| {
        matches!(
            &entry.event,
            GameEvent::Revealed { player, cards } if *player == p1 && cards.contains(&bolt)
        )
    });
    assert!(revealed, "defending player revealed the nonland top card");
    assert_eq!(
        e.state()
            .zones
            .list(ZoneLocation::Library(p1))
            .last()
            .copied(),
        Some(bolt),
        "nonland stays on top of defending player's library"
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p1)).len(),
        p1_hand_before,
        "defending player does not draw a nonland"
    );
}
