//! Oracle scenarios for Thrasios, Triton Hero.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;
use baylee_engine::event::GameEvent;
use baylee_engine::object::Status;

#[test]
fn thrasios_puts_revealed_land_onto_battlefield_tapped_without_drawing() {
    let p0 = PlayerId::new(0);
    let mut e = Duel::new(SEED, index::PLAINS)
        .battlefield(
            0,
            &[
                index::THRASIOS_TRITON_HERO,
                index::FOREST,
                index::FOREST,
                index::FOREST,
                index::FOREST,
            ],
        )
        .hand(0, &[index::ISLAND])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, p0);

    let island = hand_to_library_top(&mut e, p0, index::ISLAND);
    let hand_before = e.state().zones.list(ZoneLocation::Hand(p0)).len();
    let lib_before = library_size(&e, p0);

    tap_all_mana_but(&mut e, p0, None);
    activate(&mut e, p0, index::THRASIOS_TRITON_HERO, 0);

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::Arrange { .. })
    });
    e.apply(
        p0,
        PlayerAction::Arrange {
            piles: vec![vec![island], vec![]],
        },
    )
    .expect("scry 1 keeps the Island on top");

    // Mandatory land reveal must complete without suspending on ChooseCards.
    for _ in 0..16 {
        match e.pending().clone() {
            Pending::Priority { player, .. } => {
                if stack_is_empty(&e) {
                    break;
                }
                e.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseCards { .. } => {
                panic!("Thrasios mandatory land placement must not prompt ChooseCards");
            }
            other => panic!("unexpected pending state during Thrasios resolution: {other:?}"),
        }
    }

    assert!(stack_is_empty(&e), "Thrasios ability finished resolving");
    let island_obj = e.state().object(island).expect("Island still exists");
    assert_eq!(
        island_obj.zone,
        baylee_engine::zone::Zone::Battlefield,
        "revealed land enters the battlefield"
    );
    assert!(
        island_obj.status.contains(Status::TAPPED),
        "revealed land enters tapped"
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before,
        "hand size is unchanged when a land is revealed"
    );
    assert_eq!(
        library_size(&e, p0),
        lib_before - 1,
        "library shrinks by 1 (the land placed onto the battlefield)"
    );
}

#[test]
fn thrasios_reveals_nonland_and_draws_it_into_hand() {
    let p0 = PlayerId::new(0);
    let mut e = Duel::new(SEED, index::PLAINS)
        .battlefield(
            0,
            &[
                index::THRASIOS_TRITON_HERO,
                index::FOREST,
                index::FOREST,
                index::FOREST,
                index::FOREST,
            ],
        )
        .hand(0, &[index::LIGHTNING_BOLT])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, p0);

    let bolt = hand_to_library_top(&mut e, p0, index::LIGHTNING_BOLT);
    let hand_before = e.state().zones.list(ZoneLocation::Hand(p0)).len();
    let lib_before = library_size(&e, p0);
    let journal_before = e.journal().entries().len();

    tap_all_mana_but(&mut e, p0, None);
    activate(&mut e, p0, index::THRASIOS_TRITON_HERO, 0);

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::Arrange { .. })
    });
    e.apply(
        p0,
        PlayerAction::Arrange {
            piles: vec![vec![bolt], vec![]],
        },
    )
    .expect("scry 1 keeps Lightning Bolt on top");
    pass_until(&mut e, stack_is_empty);

    let revealed_bolt = e.journal().entries()[journal_before..].iter().any(|entry| {
        matches!(
            &entry.event,
            GameEvent::Revealed { player, cards } if *player == p0 && cards.contains(&bolt)
        )
    });
    assert!(revealed_bolt, "Thrasios reveals the nonland top card");
    assert!(
        e.state().zones.list(ZoneLocation::Hand(p0)).contains(&bolt),
        "nonland card is drawn into hand"
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1,
        "hand grows by 1 when a nonland is revealed"
    );
    assert_eq!(
        library_size(&e, p0),
        lib_before - 1,
        "library shrinks by 1 when the nonland is drawn"
    );
}

#[test]
fn thrasios_scry_to_bottom_reveals_and_places_next_card() {
    let p0 = PlayerId::new(0);
    let mut e = Duel::new(SEED, index::PLAINS)
        .battlefield(
            0,
            &[
                index::THRASIOS_TRITON_HERO,
                index::FOREST,
                index::FOREST,
                index::FOREST,
                index::FOREST,
            ],
        )
        .hand(0, &[index::ISLAND, index::LIGHTNING_BOLT])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, p0);

    // Put Island second from top and Lightning Bolt on top.
    let island = hand_to_library_top(&mut e, p0, index::ISLAND);
    let bolt = hand_to_library_top(&mut e, p0, index::LIGHTNING_BOLT);
    let hand_before = e.state().zones.list(ZoneLocation::Hand(p0)).len();

    tap_all_mana_but(&mut e, p0, None);
    activate(&mut e, p0, index::THRASIOS_TRITON_HERO, 0);

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::Arrange { .. })
    });
    e.apply(
        p0,
        PlayerAction::Arrange {
            piles: vec![vec![], vec![bolt]],
        },
    )
    .expect("scry 1 puts Lightning Bolt on the bottom");
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state().object(island).unwrap().zone,
        baylee_engine::zone::Zone::Battlefield,
        "after scrying Bolt to bottom, the next card (Island) enters tapped"
    );
    assert!(
        e.state()
            .object(island)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before,
        "no card drawn when the post-scry top card is a land"
    );
}
