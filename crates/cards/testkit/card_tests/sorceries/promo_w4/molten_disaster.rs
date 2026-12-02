//! `cards/sorceries/promo_w4/molten_disaster.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "21390513-1ed0-48f2-a7fa-020da8f803c0"
fn molten_disaster() -> CardIndex {
    card_index("21390513-1ed0-48f2-a7fa-020da8f803c0")
}

fn answer_kicker(engine: &mut Engine<RegistryLookup>, seat: PlayerId, kicked: bool) {
    match engine.pending().clone() {
        Pending::YesNo { .. } => {
            engine.apply(seat, PlayerAction::YesNo(kicked)).unwrap();
        }
        Pending::ChooseCastMode { .. } => {
            let kind = if kicked {
                CastModeKind::Kicked
            } else {
                CastModeKind::Normal
            };
            let slot = choose_cast_kind(engine, kind);
            engine.apply(seat, PlayerAction::ChooseMode(slot)).unwrap();
        }
        other => assert!(!kicked, "expected kicker prompt, got {other:?}"),
    }
}

/// `Molten Disaster` (`{X}{R}{R}`, Kicker `{R}`): when kicked, gains split
/// second on the stack (blocking `Counterspell`) and deals X damage to each
/// creature without flying and each player; when unkicked, can be countered.
#[test]
fn molten_disaster_gains_split_second_when_kicked_and_damages_nonfliers_and_players() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);

    // Case 1: kicked with X = 2 ({2}{R}{R} + {R} = 5 mana) -> split second blocks Counterspell.
    let mut kicked = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(
            1,
            &[island(), island(), serra_angel(), index::GRIZZLY_BEARS],
        )
        .hand(0, &[molten_disaster()])
        .hand(1, &[counterspell()])
        .start();
    keep_mulligans(&mut kicked);
    reach_main_phase(&mut kicked, p0);

    let cs_k = in_hand(&kicked, p1, counterspell()).unwrap();
    let angel = on_battlefield(&kicked, p1, serra_angel()).unwrap();

    tap_all_mana(&mut kicked, p0);
    cast_with_floating(&mut kicked, p0, molten_disaster());
    kicked.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    answer_kicker(&mut kicked, p0, true);

    // Pass priority to P1: P1 may still activate mana abilities, but cannot cast Counterspell.
    kicked.apply(p0, PlayerAction::PassPriority).unwrap();
    tap_all_mana(&mut kicked, p1);
    assert!(
        !priority_offer(&kicked).castable.contains(&cs_k),
        "kicked Molten Disaster has split second and blocks Counterspell"
    );

    pass_until(&mut kicked, stack_is_empty);

    assert!(in_graveyard(&kicked, p0, index::GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&kicked, p1, index::GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&kicked, p1, serra_angel()).is_some());
    assert_eq!(
        kicked.state().object(angel).unwrap().damage,
        0,
        "flying creature takes no damage"
    );
    assert_eq!(kicked.state().players[0].life, 18);
    assert_eq!(kicked.state().players[1].life, 18);

    // Case 2: unkicked with X = 2 ({2}{R}{R} = 4 mana) -> no split second, Counterspell works.
    let mut unkicked = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), mountain(), mountain()],
        )
        .battlefield(1, &[island(), island()])
        .hand(0, &[molten_disaster()])
        .hand(1, &[counterspell()])
        .start();
    keep_mulligans(&mut unkicked);
    reach_main_phase(&mut unkicked, p0);

    let cs_u = in_hand(&unkicked, p1, counterspell()).unwrap();

    tap_all_mana(&mut unkicked, p0);
    cast_with_floating(&mut unkicked, p0, molten_disaster());
    unkicked.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    answer_kicker(&mut unkicked, p0, false);

    unkicked.apply(p0, PlayerAction::PassPriority).unwrap();
    tap_all_mana(&mut unkicked, p1);
    assert!(
        priority_offer(&unkicked).castable.contains(&cs_u),
        "unkicked Molten Disaster lacks split second so Counterspell is offered"
    );
}
