//! `crates/cards/sets/1998/src/p02/righteous_fury.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn righteous_fury() -> CardIndex {
    card_index("f0ff2c1c-702d-406b-a426-4282117afe8e")
}

/// Righteous Fury ({4}{W}{W}) destroys all tapped creatures (leaving untapped
/// creatures and indestructible tapped creatures alive) and gains 2 life only
/// for each creature actually destroyed this way.
#[test]
fn righteous_fury_destroys_only_tapped_creatures_and_gains_two_life_per_destroyed() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4032, forest())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(
            1,
            &[
                index::HILL_GIANT,
                wild_elephant(),
                fangren_hunter(),
                darksteel_gargoyle(),
            ],
        )
        .hand(0, &[righteous_fury()])
        .start();
    keep_mulligans(&mut engine);

    // P1 attacks with Hill Giant, Wild Elephant, and Darksteel Gargoyle (leaving
    // Fangren Hunter untapped), dealing 3 + 3 + 3 = 9 damage to P0 (down to 11 life).
    reach_their_main_phase(&mut engine, p1);
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).expect("P1 Giant");
    let elephant = on_battlefield(&engine, p1, wild_elephant()).expect("P1 Elephant");
    let hunter = on_battlefield(&engine, p1, fangren_hunter()).expect("P1 Hunter");
    let gargoyle = on_battlefield(&engine, p1, darksteel_gargoyle()).expect("P1 Gargoyle");

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (giant, Defender::Player(p0)),
                    (elephant, Defender::Player(p0)),
                    (gargoyle, Defender::Player(p0)),
                ],
            },
        )
        .unwrap();

    reach_their_main_phase(&mut engine, p0);
    assert_eq!(life_of(&engine, p0), 11);
    let own_bear = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).expect("P0 Bear");
    assert!(!is_tapped(&engine, own_bear));
    assert!(!is_tapped(&engine, hunter));
    assert!(is_tapped(&engine, giant));
    assert!(is_tapped(&engine, elephant));
    assert!(is_tapped(&engine, gargoyle));

    cast_from_hand(&mut engine, p0, righteous_fury());
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert!(in_graveyard(&engine, p1, index::HILL_GIANT).is_some());
    assert!(in_graveyard(&engine, p1, wild_elephant()).is_some());
    assert_eq!(
        on_battlefield(&engine, p1, darksteel_gargoyle()),
        Some(gargoyle),
        "indestructible tapped creature is not destroyed"
    );
    assert_eq!(
        on_battlefield(&engine, p1, fangren_hunter()),
        Some(hunter),
        "untapped opposing creature survives"
    );
    assert_eq!(
        on_battlefield(&engine, p0, index::GRIZZLY_BEARS),
        Some(own_bear),
        "untapped own creature survives"
    );
    assert_eq!(
        life_of(&engine, p0),
        15,
        "11 + 2 * 2 = 15 life (indestructible Gargoyle was not destroyed)"
    );
    assert!(in_graveyard(&engine, p0, righteous_fury()).is_some());
}
