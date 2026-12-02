//! `cards/creatures/scg/aven_liberator.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn aven_liberator() -> CardIndex {
    card_index("0f3fff7a-cc46-4c72-9edc-fdbddd3b51b5")
}

/// Aven Liberator ({2}{W}{W} 2/3 Bird Soldier):
/// "Flying"
/// "Morph {3}{W}"
/// "When this creature is turned face up, target creature you control gains
/// protection from the color of your choice until end of turn."
#[test]
fn aven_liberator_morph_grants_protection_from_chosen_color_until_eot() {
    let mut e = lk::game(
        SEED,
        &[grizzly_bears()],
        &[grizzly_bears()],
        &[aven_liberator(), lightning_bolt()],
        &[],
    );
    let p0_bears = lk::obj(&e, lk::P0, grizzly_bears());
    let p1_bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, aven_liberator());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);
    let liberator = lk::obj(&e, lk::P0, aven_liberator());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 3)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: liberator,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected creature target prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&p0_bears));
    assert!(options.contains(&liberator));
    assert!(!options.contains(&p1_bears));
    lk::aim(&mut e, &[p0_bears], &[]);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    lk::settle(&mut e);

    assert!(keywords(&e, liberator).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, liberator), (2, 3));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected bolt targets");
    };
    assert!(!options.contains(&p0_bears));
    assert!(options.contains(&p1_bears));
    lk::aim(&mut e, &[p1_bears], &[]);
    lk::settle(&mut e);
}
