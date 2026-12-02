//! `cards/creatures/mrd/vulshok_battlemaster.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn vulshok_battlemaster() -> CardIndex {
    card_index("cf01312d-305a-4587-8f54-03ee471bdf8c")
}

/// Vulshok Battlemaster ({4}{R} 2/2 Human Warrior):
/// "Haste"
/// "When this creature enters, attach all Equipment on the battlefield to it.
/// (Control of the Equipment doesn't change.)"
#[test]
fn vulshok_battlemaster_has_haste_and_attaches_all_equipment_without_control_change() {
    let mut e = lk::game(
        SEED,
        &[index::BONESPLITTER],
        &[index::BONESPLITTER],
        &[vulshok_battlemaster()],
        &[],
    );
    let p0_bone = lk::obj(&e, lk::P0, index::BONESPLITTER);
    let p1_bone = lk::obj(&e, lk::P1, index::BONESPLITTER);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e, lk::P0, vulshok_battlemaster());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!((min, max), (2, 2));
    assert!(options.contains(&p0_bone));
    assert!(options.contains(&p1_bone));

    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: options })
        .unwrap();
    lk::settle(&mut e);

    let master = lk::obj(&e, lk::P0, vulshok_battlemaster());
    assert!(keywords(&e, master).contains(KeywordSet::HASTE));
    assert_eq!(pt(&e, master), (6, 2));
    assert_eq!(e.state().object(p1_bone).unwrap().controller, lk::P1);
    assert_eq!(e.state().object(p1_bone).unwrap().attached_to, Some(master));

    let _ = lk::attack(&mut e, &[master]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 14);
}
