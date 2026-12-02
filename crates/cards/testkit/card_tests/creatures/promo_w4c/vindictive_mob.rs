//! Vindictive Mob — {4}{B}{B} — Creature — Human Berserker (5/5)
//! "When this creature enters, sacrifice a creature.
//!  This creature can't be blocked by Saprolings."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn vindictive_mob() -> CardIndex {
    card_index("af55096c-af6b-479f-8257-144e596e89d8")
}

fn fists_of_ironwood() -> CardIndex {
    card_index("2f6a5278-23bf-47b2-a2b9-dfff7d96f3dd")
}

#[test]
fn vindictive_mob_sacrifices_on_etb_and_cannot_be_blocked_by_saprolings() {
    let mut e = lk::game(
        51,
        &[savannah_lions()],
        &[grizzly_bears()],
        &[vindictive_mob()],
        &[fists_of_ironwood()],
    );
    let lions = lk::obj(&e, lk::P0, savannah_lions());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e, lk::P0, vindictive_mob());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![lions],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    let mob = lk::obj(&e, lk::P0, vindictive_mob());
    assert!(in_graveyard(&e, lk::P0, savannah_lions()).is_some());

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(
        &mut e,
        lk::P1,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    lk::cast_at(&mut e, lk::P1, fists_of_ironwood(), &[bears], &[]);

    let saproling = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|&id| {
            e.state()
                .object(id)
                .is_some_and(|o| o.controller == lk::P1 && !o.is_card())
        })
        .expect("Saproling token created");

    reach_their_main_phase(&mut e, lk::P0);
    let blocks = lk::attack(&mut e, &[mob]);
    assert!(!lk::may_block(&blocks, saproling, mob));
    assert!(lk::may_block(&blocks, bears, mob));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 15);
}
