//! `crates/cards/sets/2005/src/rav/ethereal_usher.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn ethereal_usher() -> CardIndex {
    card_index("3ad6e495-d0e6-4b07-8f91-fe057e173975")
}

/// Ethereal Usher ({5}{U} 2/3 Spirit):
/// "{U}, {T}: Target creature can't be blocked this turn."
/// "Transmute {1}{U}{U}."
#[test]
fn ethereal_usher_makes_creature_unblockable_until_eot() {
    let mut e = lk::game(
        SEED,
        &[ethereal_usher(), index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);

    // Ability 1: {U}, {T} -> Grizzly Bears can't be blocked this turn.
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    lk::use_ability(&mut e, lk::P0, ethereal_usher(), 1, &[bears], &[]);

    let offer = lk::attack(&mut e, &[bears]);
    assert!(!lk::may_block(&offer, giant, bears));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);

    // Wears off at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let offer = lk::attack(&mut e, &[bears]);
    assert!(lk::may_block(&offer, giant, bears));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
}

#[test]
fn ethereal_usher_transmutes_for_mv_6_card() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[ethereal_usher(), index::SHIVAN_DRAGON, index::HILL_GIANT],
        &[],
    );
    let dragon = in_hand(&e, lk::P0, index::SHIVAN_DRAGON).unwrap();
    let giant = in_hand(&e, lk::P0, index::HILL_GIANT).unwrap();
    {
        let state = e.dev_state_mut(lk::P0).unwrap();
        for card in [dragon, giant] {
            state
                .move_object(
                    card,
                    ZoneLocation::Library(lk::P0),
                    ZonePosition::Top,
                    Cause::Effect,
                )
                .unwrap();
        }
    }

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 1)],
    );
    activate(&mut e, lk::P0, ethereal_usher(), 0);
    assert!(in_graveyard(&e, lk::P0, ethereal_usher()).is_some());

    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options, vec![dragon], "only MV 6 Shivan Dragon matches");
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![dragon],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, dragon), Zone::Hand);
}
