//! `cards/creatures/mv_4/elven_warhounds.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn elven_warhounds() -> CardIndex {
    card_index("ae997fee-2c1f-43c8-9dba-8b409d8e449e")
}

/// Elven Warhounds (`ae997fee-2c1f-43c8-9dba-8b409d8e449e`) — {3}{G} Creature — Dog (Partial):
/// "Whenever this creature becomes blocked by a creature, put that creature on top of its owner's library."
#[test]
fn elven_warhounds_does_not_bounce_a_blocker_instead_of_topdecking_it() {
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[elven_warhounds()])
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, P0);

    let hounds = on_battlefield(&engine, P0, elven_warhounds()).unwrap();
    let bears = on_battlefield(&engine, P1, index::GRIZZLY_BEARS).unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(hounds, Defender::Player(P1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(
            P1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(bears, hounds)],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, P1, index::GRIZZLY_BEARS).is_some());
    assert!(in_hand(&engine, P1, index::GRIZZLY_BEARS).is_none());
    assert!(on_battlefield(&engine, P0, elven_warhounds()).is_some());
}

/// The finished card, from rules revision 6 on; the tests above play it as every
/// older record does.
mod finished {
    //! Elven Warhounds: whatever blocks them goes on top of its owner's library.

    use super::*;
    use baylee_card_testkit::card_tests::legends_kit as kit;
    use baylee_core::generated::index;
    use kit::{P0, P1};

    fn card() -> CardIndex {
        card_index("ae997fee-2c1f-43c8-9dba-8b409d8e449e")
    }

    /// "Whenever this creature becomes blocked by a creature, put that creature on
    /// top of its owner's library": each of two blockers, before damage.
    #[test]
    fn every_blocker_goes_on_top_of_its_library() {
        let ogre = index::GRAY_OGRE;
        let bears = index::GRIZZLY_BEARS;
        let mut e = kit::game_now(SEED, &[card()], &[ogre, bears], &[], &[]);
        let hounds = kit::obj(&e, P0, card());
        let blockers = [kit::obj(&e, P1, ogre), kit::obj(&e, P1, bears)];
        kit::attack(&mut e, &[hounds]);
        kit::block(&mut e, &blockers.map(|b| (b, hounds)));
        kit::settle(&mut e);
        let mut top = kit::top_of(&e, P1, 2);
        top.sort_unstable();
        let mut both = blockers.to_vec();
        both.sort_unstable();
        assert_eq!(top, both);
        kit::through_combat(&mut e);
        assert_eq!(kit::zone_of(&e, hounds), Zone::Battlefield);
        assert_eq!(kit::life(&e, P1), 20, "it stays blocked");
    }
}
