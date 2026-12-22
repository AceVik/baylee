//! `cards/creatures/mv_3/tempting_licid.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_card_testkit::card_tests::licid_kit;
use baylee_core::generated::index;

fn tempting_licid() -> CardIndex {
    card_index("3b2206ed-55e9-4735-b969-59d9e089bb10")
}

/// The Licid's own sentences, and "All creatures able to block enchanted
/// creature do so": neither one block of two nor a block elsewhere will do.
/// Below revision 6 the Licid was a body.
#[test]
fn tempting_licid_draws_every_able_blocker_to_the_creature_it_enchants() {
    let green = [(ManaColor::Green, 1)];
    licid_kit::lifecycle(tempting_licid(), &green, &green, lk::P0, |_, _, _| {});

    let mut e = lk::game_now(
        SEED,
        &[tempting_licid(), gray_ogre(), index::HILL_GIANT],
        &[index::SAVANNAH_LIONS, index::PEARLED_UNICORN],
        &[],
        &[],
    );
    let ogre = lk::obj(&e, lk::P0, gray_ogre());
    let giant = lk::obj(&e, lk::P0, index::HILL_GIANT);
    licid_kit::enchant(&mut e, tempting_licid(), &green, ogre);
    lk::attack(&mut e, &[ogre, giant]);
    let lions = lk::obj(&e, lk::P1, index::SAVANNAH_LIONS);
    let unicorn = lk::obj(&e, lk::P1, index::PEARLED_UNICORN);
    for refused in [
        vec![],
        vec![(lions, ogre)],
        vec![(lions, ogre), (unicorn, giant)],
    ] {
        assert!(
            e.apply(
                lk::P1,
                PlayerAction::DeclareBlockers {
                    blockers: refused.clone()
                }
            )
            .is_err(),
            "{refused:?} leaves a creature that could block the Ogre"
        );
    }
    lk::block(&mut e, &[(lions, ogre), (unicorn, ogre)]);

    assert!(lk::offers_no_ability_at(5, tempting_licid()));
}
