//! `crates/cards/sets/1998/src/p02/renewing_touch.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn renewing_touch() -> CardIndex {
    card_index("1bd5fd97-f898-4e17-9e8f-5fa93b9eef71")
}

/// Renewing Touch ({G}) targets any number of creature cards in your own
/// graveyard (excluding noncreature cards and opponents' graveyards) and
/// shuffles the chosen cards into your library.
fn renewing_touch_shuffles_chosen_creature_cards_from_your_graveyard_into_library_at(
    revision: u16,
) {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4029, forest())
        .battlefield(0, &[forest()])
        .hand(
            0,
            &[
                renewing_touch(),
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
                wild_elephant(),
                plains(),
            ],
        )
        .hand(1, &[fangren_hunter()])
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: revision,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gy_bears = hand_to_graveyard(&mut engine, p0, index::GRIZZLY_BEARS);
    let gy_giant = hand_to_graveyard(&mut engine, p0, index::HILL_GIANT);
    let gy_elephant = hand_to_graveyard(&mut engine, p0, wild_elephant());
    let gy_plains = hand_to_graveyard(&mut engine, p0, plains());
    let p1_gy_hunter = hand_to_graveyard(&mut engine, p1, fangren_hunter());
    let lib_before = library_size(&engine, p0);

    cast_from_hand(&mut engine, p0, renewing_touch());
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
    assert_eq!((min, max), (0, 3));
    assert_eq!(options.len(), 3);
    assert!(options.contains(&gy_bears));
    assert!(options.contains(&gy_giant));
    assert!(options.contains(&gy_elephant));
    assert!(!options.contains(&gy_plains), "noncreature card excluded");
    assert!(
        !options.contains(&p1_gy_hunter),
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

    assert_eq!(library_size(&engine, p0), lib_before + 2);
    assert_eq!(
        engine.state().object(gy_bears).map(|o| o.zone),
        Some(Zone::Library)
    );
    assert_eq!(
        engine.state().object(gy_giant).map(|o| o.zone),
        Some(Zone::Library)
    );
    assert!(
        in_graveyard(&engine, p0, wild_elephant()).is_some(),
        "unchosen creature stays in graveyard"
    );
    assert!(in_graveyard(&engine, p0, plains()).is_some());
    assert!(in_graveyard(&engine, p1, fangren_hunter()).is_some());
    assert!(in_graveyard(&engine, p0, renewing_touch()).is_some());
}

/// Played at rules revision 3, which changed the card in the regeneration
/// of 17.12.2026, and at 2, which plays its legacy copy
/// (`COMPAT(rules_revision 3)`).
#[test]
fn renewing_touch_shuffles_chosen_creature_cards_from_your_graveyard_into_library() {
    renewing_touch_shuffles_chosen_creature_cards_from_your_graveyard_into_library_at(
        // The legacy copy, below the fix of revision 3.
        2,
    );
    renewing_touch_shuffles_chosen_creature_cards_from_your_graveyard_into_library_at(
        baylee_core::preset::RULES_REVISION,
    );
}
