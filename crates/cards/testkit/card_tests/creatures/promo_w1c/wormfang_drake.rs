//! `cards/creatures/jud/wormfang_drake.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn wormfang_drake() -> CardIndex {
    card_index("d37c4e77-5023-4d13-9cfe-a43f513364bf")
}

/// Wormfang Drake ({2}{U} 3/4 Nightmare Drake):
/// "Flying"
/// "When this creature enters, sacrifice it unless you exile a creature you control other than it."
/// "When this creature leaves the battlefield, return the exiled card to the
/// battlefield under its owner's control."
#[test]
fn wormfang_drake_champions_controlled_creature_and_returns_it_on_ltb() {
    let mut e = lk::game(
        SEED,
        &[grizzly_bears()],
        &[savannah_lions()],
        &[wormfang_drake(), unsummon()],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, grizzly_bears());
    let lions = lk::obj(&e, lk::P1, savannah_lions());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, wormfang_drake());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!("waited for Champion prompt");
    };
    assert_eq!((min, max), (0, 1));
    assert!(options.contains(&bears));
    assert!(!options.contains(&lions));
    assert_eq!(options.len(), 1);

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![bears],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    let drake = lk::obj(&e, lk::P0, wormfang_drake());
    assert!(keywords(&e, drake).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, drake), (3, 4));
    assert_eq!(lk::zone_of(&e, bears), Zone::Exile);

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut e, lk::P0, unsummon(), &[drake], &[]);

    assert!(in_hand(&e, lk::P0, wormfang_drake()).is_some());
    assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield);
    assert_eq!(e.state().object(bears).unwrap().controller, lk::P0);
}

#[test]
fn wormfang_drake_sacrificed_if_no_other_creature_or_declined() {
    let mut e = lk::game(SEED, &[], &[], &[wormfang_drake()], &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, wormfang_drake());
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P0, wormfang_drake()).is_some());

    let mut e2 = lk::game(SEED, &[grizzly_bears()], &[], &[wormfang_drake()], &[]);
    lk::float(
        &mut e2,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e2, lk::P0, wormfang_drake());
    pass_until(&mut e2, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e2.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut e2);
    assert!(in_graveyard(&e2, lk::P0, wormfang_drake()).is_some());
    assert!(on_battlefield(&e2, lk::P0, grizzly_bears()).is_some());
}
