//! `cards/sorceries/promo_w4/fury_of_the_horde.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "c90e2db7-6973-4243-9645-265fd3bc8546"
fn fury_of_the_horde() -> CardIndex {
    card_index("c90e2db7-6973-4243-9645-265fd3bc8546")
}

/// `Fury of the Horde` (`{5}{R}{R}`): may be cast for free by exiling two red
/// cards from hand (excluding nonred cards), untaps creatures that attacked
/// this turn, and creates an additional combat phase followed by a main phase.
#[test]
fn fury_of_the_horde_pitches_two_red_cards_and_grants_extra_combat() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[index::GRIZZLY_BEARS])
        .hand(
            0,
            &[
                fury_of_the_horde(),
                lightning_bolt(),
                index::SHOCK,
                plains(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let bolt = in_hand(&engine, p0, lightning_bolt()).unwrap();
    let shock = in_hand(&engine, p0, index::SHOCK).unwrap();
    let p0_plains = in_hand(&engine, p0, plains()).unwrap();
    let fury = in_hand(&engine, p0, fury_of_the_horde()).unwrap();

    // First combat phase: Bears attacks for 2 and becomes tapped.
    lk::attack(&mut engine, &[bears]);
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    assert_eq!(engine.state().players[1].life, 18);
    assert!(is_tapped(&engine, bears));

    // In second main phase with 0 lands: cast Fury of the Horde by pitching 2 red cards.
    engine
        .apply(p0, PlayerAction::CastSpell { card: fury })
        .unwrap();
    let mut pitches = [bolt, shock].into_iter();
    for _ in 0..8 {
        match engine.pending().clone() {
            Pending::ChooseCastMode { options, .. } => {
                let alt = options
                    .iter()
                    .position(|o| matches!(o.kind, CastModeKind::Alternative(_)))
                    .expect("pitch alternative cost offered");
                engine.apply(p0, PlayerAction::ChooseMode(alt)).unwrap();
            }
            Pending::ChooseCards { options, max, .. } => {
                assert_eq!(max, 1);
                assert!(
                    !options.contains(&p0_plains),
                    "nonred Plains cannot be exiled to cast Fury of the Horde"
                );
                let red = pitches.next().expect("two red cards pitched");
                assert!(options.contains(&red));
                engine
                    .apply(p0, PlayerAction::ChooseObjects { objects: vec![red] })
                    .unwrap();
            }
            _ => break,
        }
    }
    assert!(pitches.next().is_none(), "both red cards were pitched");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(bolt).unwrap().zone, Zone::Exile);
    assert_eq!(engine.state().object(shock).unwrap().zone, Zone::Exile);
    assert_eq!(engine.state().object(p0_plains).unwrap().zone, Zone::Hand);
    assert!(
        !is_tapped(&engine, bears),
        "creatures that attacked this turn were untapped"
    );

    // Additional combat phase fires on the same turn (turn 1) followed by a main phase.
    lk::attack(&mut engine, &[bears]);
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    assert_eq!(
        engine.state().turn.number,
        1,
        "still turn 1 after extra combat"
    );
    assert_eq!(
        engine.state().players[1].life,
        16,
        "Bears dealt 2 more damage in the additional combat phase"
    );
}
