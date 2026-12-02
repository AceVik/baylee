//! `crates/cards/sets/2007/src/fut/whip_spine_drake.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn whip_spine_drake() -> CardIndex {
    card_index("70e165a1-494a-4728-8d7e-1a9f306414db")
}

#[test]
fn whip_spine_drake_casts_face_down_and_morphs_face_up() {
    let (mut e, p0, _p1) = cr_start(Duel::new(SEED, island()).hand(0, &[whip_spine_drake()]));
    {
        let pool = &mut e.dev_state_mut(p0).unwrap().players[0].mana_pool;
        pool.add(ManaColor::White, 1);
        pool.add(ManaColor::Colorless, 5);
    }
    e.refresh_offer();
    cast_with_floating(&mut e, p0, whip_spine_drake());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let disguise = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(p0, PlayerAction::ChooseMode(disguise)).unwrap();
    }
    pass_until(&mut e, stack_is_empty);

    let drake = on_battlefield(&e, p0, whip_spine_drake()).expect("face-down Drake");
    assert!(
        e.state()
            .object(drake)
            .expect("Drake")
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, drake), (2, 2));

    e.apply(
        p0,
        PlayerAction::ActivateAbility {
            source: drake,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    assert!(
        !e.state()
            .object(drake)
            .expect("Drake")
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, drake), (3, 3));
    assert!(keywords(&e, drake).contains(KeywordSet::FLYING));
}
