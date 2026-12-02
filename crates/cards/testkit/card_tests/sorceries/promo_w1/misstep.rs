//! `crates/cards/sets/1999/src/mmq/misstep.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn misstep() -> CardIndex {
    card_index("4ee994a1-fd3b-43cf-be3c-9c705e60754a")
}

/// Misstep ({1}{U}) stops target player's creatures from untapping during
/// their next untap step, leaves their noncreature permanents free to untap,
/// and expires before the untap step after that.
#[test]
fn misstep_skips_one_untap_for_target_players_creatures_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4024, forest())
        .battlefield(0, &[island(), island()])
        .battlefield(1, &[plains(), index::GRIZZLY_BEARS])
        .hand(0, &[misstep()])
        .start();
    keep_mulligans(&mut engine);

    // On P1's turn, tap P1's Plains for mana and attack with P1's Bears so both
    // permanents enter P0's turn tapped through real gameplay.
    reach_their_main_phase(&mut engine, p1);
    let p1_plains = on_battlefield(&engine, p1, plains()).expect("P1 Plains");
    let p1_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).expect("P1 Bears");
    engine
        .apply(p1, PlayerAction::ActivateManaAbility { source: p1_plains })
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(p1_bears, Defender::Player(p0))],
            },
        )
        .unwrap();

    // P0's main phase: cast Misstep targeting P1 while both permanents are tapped.
    reach_their_main_phase(&mut engine, p0);
    assert!(is_tapped(&engine, p1_bears));
    assert!(is_tapped(&engine, p1_plains));

    cast_from_hand(&mut engine, p0, misstep());
    let Pending::ChoosePlayer { player, options } = engine.pending().clone() else {
        panic!("expected target player choice, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!(options, vec![p0, p1]);
    engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));
    assert!(in_graveyard(&engine, p0, misstep()).is_some());

    // P1's next untap step: Plains untaps, Bears stays tapped.
    reach_their_main_phase(&mut engine, p1);
    assert!(
        is_tapped(&engine, p1_bears),
        "target player's creature must not untap during their next untap step"
    );
    assert!(
        !is_tapped(&engine, p1_plains),
        "noncreature permanents still untap normally"
    );

    // One full turn cycle later: Misstep has expired and Bears untaps normally.
    reach_their_main_phase(&mut engine, p0);
    reach_their_main_phase(&mut engine, p1);
    assert!(
        !is_tapped(&engine, p1_bears),
        "creature untaps normally on the following untap step"
    );
}
