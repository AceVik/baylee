//! `cards/creatures/mv_5/mischievous_quanar.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn mischievous_quanar() -> CardIndex {
    card_index("30e3e48c-98dc-4d27-b7ea-e81d39f7d24e")
}

fn is_face_down(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    e.state()
        .object(id)
        .unwrap()
        .status
        .contains(Status::FACE_DOWN)
}

/// "{3}{U}{U}: Turn this creature face down." "Morph {1}{U}{U}." "When this
/// creature is turned face up, copy target instant or sorcery spell. You may
/// choose new targets for that copy." Turned down, it is a 2/2. Turned up over
/// a Lightning Bolt at player 1, it copies the Bolt, and the copy is aimed at
/// the Ogre.
#[test]
fn mischievous_quanar_turns_down_and_copies_a_spell_as_it_turns_up() {
    let mut e = lk::game_now(
        SEED,
        &[mischievous_quanar()],
        &[gray_ogre()],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let quanar = lk::obj(&e, lk::P0, mischievous_quanar());
    let ogre = lk::obj(&e, lk::P1, gray_ogre());
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 5)]);
    lk::use_ability(&mut e, lk::P0, mischievous_quanar(), 0, &[], &[]);
    assert!(is_face_down(&e, quanar));
    assert_eq!(pt(&e, quanar), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1), (ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, lk::P0, index::LIGHTNING_BOLT);
    lk::aim(&mut e, &[], &[lk::P1]);
    let bolt = *e
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .last()
        .expect("the Bolt waits");
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: quanar,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("turned up for its morph cost");
    assert!(!is_face_down(&e, quanar));
    assert_eq!(pt(&e, quanar), (3, 3));
    lk::aim(&mut e, &[bolt], &[]);
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseTargets { .. } | Pending::YesNo { .. }
        )
    });
    if matches!(e.pending(), Pending::YesNo { .. }) {
        lk::yes_no(&mut e, true);
    }
    lk::aim(&mut e, &[ogre], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, ogre), Zone::Graveyard, "the copy");
    assert_eq!(lk::life(&e, lk::P1), 17, "the Bolt");
}

/// Below rules revision 6 the card was a stub: it had no ability, and no
/// morph to be cast face down for.
#[test]
fn mischievous_quanar_had_no_ability_below_revision_6() {
    assert!(lk::offers_no_ability_at(5, mischievous_quanar()));
}
