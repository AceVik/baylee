//! `cards/artifacts/.../executioner_s_hood.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn executioner_s_hood() -> CardIndex {
    card_index("041738f9-7465-4a6c-8046-a897d88cbcdd")
}

fn grizzly_bears() -> CardIndex {
    card_index("14c8f55d-d177-4c25-a931-ebeb9e6062a0")
}

/// Equipped creature has intimidate: only artifact creatures or creatures
/// sharing a color with it can block it.
#[test]
fn executioner_s_hood_intimidate_restricts_blockers_to_shared_color_or_artifact() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[executioner_s_hood(), gray_ogre(), plains(), plains()])
        .battlefield(1, &[grizzly_bears(), hill_giant(), ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let bears = on_battlefield(&engine, p1, grizzly_bears()).expect("Bears on board");
    let giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");
    let thopter = on_battlefield(&engine, p1, ornithopter()).expect("Ornithopter on board");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, executioner_s_hood(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(keywords(&engine, ogre).contains(KeywordSet::INTIMIDATE));

    let blocks = attack_and_collect_blocks(&mut engine, ogre, p1);
    let can_block = |id: ObjectId| {
        blocks
            .iter()
            .any(|opt| opt.blocker == id && opt.attackers.contains(&ogre))
    };
    assert!(
        !can_block(bears),
        "green Grizzly Bears cannot block red intimidate"
    );
    assert!(can_block(giant), "red Hill Giant shares red and can block");
    assert!(
        can_block(thopter),
        "artifact creature Ornithopter can block"
    );
}
