//! Villainous Ogre — {2}{B} — Creature — Ogre Warrior (3/2)
//! "This creature can't block.
//!  As long as you control a Demon, this creature has '{B}: Regenerate this creature.'"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn villainous_ogre() -> CardIndex {
    card_index("30b54308-73c7-4352-a62c-10f69ab6ff22")
}

fn lady_orca() -> CardIndex {
    card_index("fcae9e87-50af-46b4-ab48-42ed92985e10")
}

#[test]
fn villainous_ogre_cannot_block_and_gains_regenerate_only_while_controlling_a_demon() {
    let mut e = lk::game(
        56,
        &[villainous_ogre()],
        &[grizzly_bears()],
        &[],
        &[lightning_bolt()],
    );
    let ogre = lk::obj(&e, lk::P0, villainous_ogre());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("expected priority");
    };
    assert!(!legal.abilities.iter().any(|&(src, _)| src == ogre));

    reach_their_main_phase(&mut e, lk::P1);
    let blocks = lk::attack(&mut e, &[bears]);
    assert!(!lk::may_block(&blocks, ogre, bears));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    let mut e2 = lk::game(
        57,
        &[villainous_ogre(), lady_orca()],
        &[],
        &[],
        &[lightning_bolt(), swords_to_plowshares()],
    );
    let ogre2 = lk::obj(&e2, lk::P0, villainous_ogre());
    let demon = lk::obj(&e2, lk::P0, lady_orca());

    lk::float(&mut e2, lk::P0, &[(ManaColor::Black, 1)]);
    let Pending::Priority { legal, .. } = e2.pending().clone() else {
        panic!("expected priority");
    };
    let (_, regen_idx) = legal
        .abilities
        .iter()
        .copied()
        .find(|&(src, _)| src == ogre2)
        .expect("Demon grants regenerate ability");
    e2.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: ogre2,
            ability_index: regen_idx,
        },
    )
    .unwrap();
    lk::settle(&mut e2);

    lk::pass_once(&mut e2);
    lk::float(
        &mut e2,
        lk::P1,
        &[(ManaColor::Red, 1), (ManaColor::White, 1)],
    );
    lk::cast_at(&mut e2, lk::P1, lightning_bolt(), &[ogre2], &[]);
    assert!(on_battlefield(&e2, lk::P0, villainous_ogre()).is_some());
    assert!(lk::tapped(&e2, ogre2));

    if matches!(e2.pending(), Pending::Priority { player, .. } if *player == lk::P0) {
        lk::pass_once(&mut e2);
    }
    lk::cast_at(&mut e2, lk::P1, swords_to_plowshares(), &[demon], &[]);
    if matches!(e2.pending(), Pending::Priority { player, .. } if *player == lk::P1) {
        lk::pass_once(&mut e2);
    }
    lk::float(&mut e2, lk::P0, &[(ManaColor::Black, 1)]);
    let Pending::Priority { legal, .. } = e2.pending() else {
        panic!("expected priority");
    };
    assert!(!legal.abilities.iter().any(|&(src, _)| src == ogre2));
}
