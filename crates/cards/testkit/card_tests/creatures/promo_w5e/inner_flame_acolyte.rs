//! `crates/cards/sets/2007/src/lrw/inner_flame_acolyte.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn inner_flame_acolyte() -> CardIndex {
    card_index("699812af-4dba-49dc-987d-67e472a68971")
}

#[test]
fn inner_flame_acolyte_evoke_pumps_and_grants_haste() {
    let (mut e, p0, p1) =
        cr_start(Duel::new(SEED, mountain()).hand(0, &[gray_ogre(), inner_flame_acolyte()]));
    float_all_mana(&mut e, p0, 4);
    cast_with_floating(&mut e, p0, gray_ogre());
    pass_until(&mut e, stack_is_empty);
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");

    cast_with_floating(&mut e, p0, inner_flame_acolyte());
    let evoke = choose_cast_kind(&e, CastModeKind::Alternative(0));
    e.apply(p0, PlayerAction::ChooseMode(evoke)).unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![ogre], vec![]);
    pass_until(&mut e, stack_is_empty);

    assert!(on_battlefield(&e, p0, inner_flame_acolyte()).is_none());
    assert_eq!(pt(&e, ogre), (4, 2));
    assert!(keywords(&e, ogre).contains(KeywordSet::HASTE));

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(ogre, Defender::Player(p1))],
        },
    )
    .unwrap();
    finish_combat(&mut e);
    assert_eq!(e.state().players[1].life, 16);
}
