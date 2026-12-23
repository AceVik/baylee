//! `cards/creatures/mv_3/bone_dancer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn bone_dancer() -> CardIndex {
    card_index("13b5c9ef-d0e3-453d-ae5e-8de4f310cc38")
}

/// `Bone Dancer` ({1}{B}{B}, 2/2 Creature — Zombie, `Coverage::Partial`) is
/// played as its 2/2 body: attacking unblocked it asks no question and deals
/// its 2 combat damage (the card's "may … assigns no combat damage" option is
/// not offered, because that was a drawback without the graveyard half).
#[test]
fn bone_dancer_attacks_unblocked_for_two_and_asks_nothing() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp()])
        .hand(0, &[bone_dancer()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, bone_dancer());
    pass_until(&mut engine, stack_is_empty);
    let dancer = on_battlefield(&engine, p0, bone_dancer()).unwrap();
    assert_eq!(pt(&engine, dancer), (2, 2));

    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(dancer, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    // `pass_until` answers a "may" with yes and would hide an offered trigger;
    // walking to P1's main phase without a stop proves none stands on the stack
    // by the time combat damage is dealt.
    reach_their_main_phase(&mut engine, p1);

    assert_eq!(engine.state().players[p1.get() as usize].life, 18);
    assert_eq!(engine.state().players[p0.get() as usize].life, 20);
}

/// The finished card, from rules revision 6 on; the tests above play it as every
/// older record does.
mod finished {
    //! Bone Dancer: unblocked, it raises the top creature of the defender's
    //! graveyard instead of hitting.

    use super::*;
    use baylee_card_testkit::card_tests::legends_kit as kit;
    use baylee_core::generated::index;
    use kit::{P0, P1};

    fn card() -> CardIndex {
        card_index("13b5c9ef-d0e3-453d-ae5e-8de4f310cc38")
    }

    /// "Whenever this creature attacks and isn't blocked, you may put the top
    /// creature card of defending player's graveyard onto the battlefield under your
    /// control. If you do, this creature assigns no combat damage this turn."
    #[test]
    fn unblocked_it_raises_the_top_creature_card() {
        let (bears, ogre, bolt) = (
            index::GRIZZLY_BEARS,
            index::GRAY_OGRE,
            index::LIGHTNING_BOLT,
        );
        for yes in [true, false] {
            let mut e = kit::game_now(SEED, &[card()], &[], &[], &[bears, ogre, bolt]);
            let dancer = kit::obj(&e, P0, card());
            let under = kit::into_graveyard(&mut e, P1, bears);
            let top = kit::into_graveyard(&mut e, P1, ogre);
            kit::into_graveyard(&mut e, P1, bolt);
            kit::attack(&mut e, &[dancer]);
            kit::block(&mut e, &[]);
            assert_eq!(kit::until_asked(&mut e), P0);
            kit::yes_no(&mut e, yes);
            kit::through_combat(&mut e);
            assert_eq!(kit::zone_of(&e, under), Zone::Graveyard);
            if yes {
                let raised = e.state().object(top).unwrap();
                assert_eq!((raised.zone, raised.controller), (Zone::Battlefield, P0));
            } else {
                assert_eq!(kit::zone_of(&e, top), Zone::Graveyard);
            }
            assert_eq!(kit::life(&e, P1), if yes { 20 } else { 18 });
        }
    }

    /// With no creature card there is nothing to do, and it hits.
    #[test]
    fn an_empty_graveyard_costs_it_nothing() {
        let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
        let dancer = kit::obj(&e, P0, card());
        kit::attack(&mut e, &[dancer]);
        kit::block(&mut e, &[]);
        kit::through_combat(&mut e);
        assert_eq!(kit::life(&e, P1), 18);
    }
}
