//! `crates/cards/sets/2007/src/lrw/cloudthresher.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn cloudthresher() -> CardIndex {
    card_index("ab0e2aa0-1ddd-4a4c-b7cd-4063caaa8bcd")
}

#[test]
fn cloudthresher_evoke_flashes_sweeps_fliers_and_burns_players() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(1, &[serra_angel(), gray_ogre()])
            .hand(0, &[cloudthresher()]),
    );
    let angel = on_battlefield(&e, p1, serra_angel()).expect("opp Angel");
    let ogre = on_battlefield(&e, p1, gray_ogre()).expect("opp Ogre");
    reach_their_main_phase(&mut e, p1);
    e.apply(p1, PlayerAction::PassPriority).unwrap();

    float_all_mana(&mut e, p0, 4);
    cast_with_floating(&mut e, p0, cloudthresher());
    let evoke = choose_cast_kind(&e, CastModeKind::Alternative(0));
    e.apply(p0, PlayerAction::ChooseMode(evoke)).unwrap();
    pass_until(&mut e, stack_is_empty);

    assert!(on_battlefield(&e, p0, cloudthresher()).is_none());
    assert_eq!(e.state().object(angel).expect("Angel").damage, 2);
    assert_eq!(e.state().object(ogre).expect("Ogre").damage, 0);
    assert_eq!(
        (e.state().players[0].life, e.state().players[1].life),
        (18, 18)
    );
}
